//! Scripts can join points and assign guards after creating a prefab. The
//! spawned XML no longer describes those routes. Keep the connection order
//! because a patrol can choose a branch by index.
use super::*;
use crate::objects::{
    movementobject::MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID as TARGET,
    pathpointobject::PATH_POINT_OBJECT_CONNECTION_IDS as CONNECTIONS,
};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Routes {
    pub(super) ids: Vec<i32>,
    edges: Vec<Vec<i32>>,
    targets: Vec<i32>,
}

impl Routes {
    pub(super) unsafe fn capture(graph: Ptr) -> Self {
        unsafe {
            let points =
                view::elements::<8>(graph.add(SCENE_GRAPH_PATH_POINTS)).read_slice::<Ptr>();
            let actors =
                view::elements::<8>(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS)).read_slice::<Ptr>();
            Self {
                ids: points.iter().map(|&p| ffi::object_get_id(p)).collect(),
                edges: points
                    .iter()
                    .map(|&p| {
                        view::elements::<4>(p.add(CONNECTIONS))
                            .read_slice::<i32>()
                            .to_vec()
                    })
                    .collect(),
                targets: actors
                    .iter()
                    .map(|&actor| actor.add(TARGET).cast::<i32>().read())
                    .collect(),
            }
        }
    }

    pub(super) fn validate(&self, actors: &[i32]) -> Result<(), &'static str> {
        let points: BTreeSet<_> = self.ids.iter().copied().collect();
        if self.ids.len() != points.len()
            || self.ids.len() != self.edges.len()
            || self.targets.len() != actors.len()
            || self.edges.iter().flatten().any(|id| !points.contains(id))
            || self.targets.iter().any(|id| !(-1..=1_048_576).contains(id))
        {
            return Err("invalid patrol route in checkpoint");
        }
        Ok(())
    }

    // Some character files keep an editor-local connection to their own
    // original ID. Recreating the actor also recreates that value. Leave an
    // unchanged field alone, but never introduce a dangling target from a
    // checkpoint. Both arrays are in the verified roster order here.
    pub(super) fn check_targets(&self, rebuilt: &Self, actors: &[i32]) -> Result<(), &'static str> {
        let destinations = self
            .ids
            .iter()
            .chain(actors)
            .copied()
            .collect::<BTreeSet<_>>();
        if self.ids != rebuilt.ids
            || self.targets.len() != rebuilt.targets.len()
            || self
                .targets
                .iter()
                .zip(&rebuilt.targets)
                .any(|(&target, &original)| {
                    target != original && target != -1 && !destinations.contains(&target)
                })
        {
            return Err("invalid guard target in checkpoint");
        }
        Ok(())
    }

    // The roster has already verified and reordered both object arrays.
    // Calling ConnectTo here would duplicate reciprocal edges and invoke
    // AI reset callbacks while the VM is still being restored.
    pub(super) unsafe fn restore(&self, graph: Ptr) {
        unsafe {
            let points =
                view::elements::<8>(graph.add(SCENE_GRAPH_PATH_POINTS)).read_slice::<Ptr>();
            for (&point, edges) in points.iter().zip(&self.edges) {
                let ids = point.add(CONNECTIONS);
                crate::view::records::WORD.resize(ids, edges.len() as u64);
                view::elements::<4>(ids)
                    .write_slice::<i32>()
                    .copy_from_slice(edges);
            }
            let actors =
                view::elements::<8>(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS)).read_slice::<Ptr>();
            for (&actor, &target) in actors.iter().zip(&self.targets) {
                let current = actor.add(TARGET).cast::<i32>();
                if current.read() != target {
                    current.write(target);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_routes_before_touching_the_scene() {
        let actors = [1, 6];
        let mut graph = Routes {
            ids: vec![2, 3, 4],
            edges: vec![vec![4, 3], vec![2], vec![2]],
            targets: vec![3, 1],
        };
        assert!(graph.validate(&actors).is_ok());
        assert_eq!(graph.edges[0], [4, 3]);
        let authored = graph.clone();
        graph.targets[1] = -1;
        assert!(graph.validate(&actors).is_ok());
        assert!(graph.check_targets(&authored, &actors).is_ok());
        graph.targets[0] = -2;
        assert!(graph.validate(&actors).is_err());
        graph.targets[0] = 7;
        assert!(graph.check_targets(&authored, &actors).is_err());
        assert!(graph.check_targets(&graph, &actors).is_ok());
        graph.targets[0] = 4;
        assert!(graph.check_targets(&authored, &actors).is_ok());
        graph.targets[0] = 3;
        graph.edges[0][0] = 6;
        assert!(graph.validate(&actors).is_err());
    }
}
