# Lichenthrope game content

This folder contains the scripts, mod packages, shaders and data overrides
derived from [Overdone 0.46.2](https://github.com/MikeECunningham/Overdone/tree/4bd8ebac35cb24612a07c9a69272474cf9f46878).
See [LICENSE](LICENSE) and the notices in the individual files. The renderer
menu and defaults here follow Lichenthrope's supported backends.

The game reads the original models, animations, maps, music and other assets
from the player's own Overgrowth installation. Keep that installation separate.

The client uses this folder when launched through Cargo. Add new files to
[the packaging manifest](../overgrowth/package/overrides.txt) as well.
The packaging tests check that every file under Data is listed and present.
