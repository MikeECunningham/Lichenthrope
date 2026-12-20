# PvE progression

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

Choose **Setup → Progression** before starting Campaign, Arena or Survival. **Setup → Unlocks** controls the separate [profile rewards](CLIENT.md#progression-and-local-profiles). To try a match with the reference session packages installed, use the following command.

```sh
target/debug/lichenthrope-prototype --mode Survival --rules examples/overdone.json --save expedition.ltln
```

## Shopping

Hold **B** to browse in live play. The scheduled shop opens automatically. A live shop leaves combat running. A scheduled break freezes combat for everyone, including bots.

| Action | Keyboard and mouse | Second seat |
| --- | --- | --- |
| Open live shop | Hold B | Hold left stick button |
| Highlight offer | Wheel or Up and Down | D-pad up and down |
| Change page | Left and Right or Page Up and Page Down | D-pad left and right |
| Choose offer | Click or Enter | South face button |
| Choose free upgrade | 1 through 4 or select its row | Select its row |
| Change individual upgrade recipient | C or click the shop heading | North face button |
| Heal team | H | Left trigger |
| Sell floor items | F | West face button |
| Toggle ready | Space | Right trigger |

A shared team has one wallet and one buyer. The host leads their own team even after a seat swap. Other teams use their first human seat. In individual mode, companions share the leader's wallet and other players have separate wallets. Select yourself or a companion at the top of the catalog. Stat, armor, race, training and weapon purchases apply to the selected unit only. Free rolls apply to the buyer. The host can select **Start now** to end a scheduled break early. A successful purchase cancels that buyer's ready state. A dead leader can still shop during a break.

Survival waits ten seconds after the final kill to open the shop. A finite shop timer adds to the ten-second deployment countdown. The unlimited setting waits for all buyers or a host override. On a surviving team with paid healing off, fallen members return at deployment. With the shop and paid healing on, a fallen member needs some healing to return. A partial team heal spends the available balance to raise the lowest health levels first. The full price increases with completed rounds. Damage and healing apply to separate bone and bleed health pools.

## What persists

* **XP** can come from damage, kills, checkpoints, rounds and matches. Pooled XP becomes spendable at a milestone. Damage penalties affect the pool. Death penalties draw from it before committed XP. A handicap gives that actor's wallet committed XP on death.
* **Stats** taper over the first twenty ranks to a fixed minimum gain. A shared purchase upgrades all eligible recipients at the sum of their individual costs. The cap is fifty ranks. Luck appears only with free choices enabled. Each party member, including bots, gets a chance to trigger one shared offer. Each draw removes the selected option and recalculates the weights by price tier.
* **Armor** upgrades one location at a time. Forearms, shoulders and thighs begin with wood. Larger pieces begin with chitin. The highest material is Therium grey. Within a tier, humans take priority over bots. Race and companion training also serve the lowest eligible rank first.
* **Equipment** bought in the shop keeps its identity when carried, thrown or dropped. A two-handed item reserves both hands. A free belt slot can hold a dagger. Stored items can be reassigned within the wallet's group. A dropped purchase returns to its assigned owner when possible, including an alternate legal slot. A held purchase stays with its wielder. Only found items can be sold. Selling from a slot pays half the catalog price. The host can sell loose found items for a tenth, split among the team’s wallets.
* **Saves** preserve balances, fractional earnings, ranks, ownership, remaining choices, deadlines and readiness. A replay uses the unlock list chosen when the match began. Local profile changes cannot change an existing recording.

See [packages](packages.md) for bundle settings, deterministic scripting and price overrides.
