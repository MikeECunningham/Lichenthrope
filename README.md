# Lichenthrope

Lichenthrope is a Rust and Bevy port of [Wolfire’s Overgrowth](https://github.com/WolfireGames/overgrowth), based on the [Overdone](https://github.com/MikeECunningham/Overdone) fork. Overdone builds on the multiplayer work of [Overgrowth Online](https://github.com/crxhvrd/overgrowth-online). Lichenthrope adds a deterministic simulation, a new way to play online and replays you can step back into.

[Download for Windows or Linux](https://github.com/MikeECunningham/Lichenthrope/releases) · [Play guide](overgrowth/PLAY.md) · [Build and technical guide](DEVELOPMENT.md)

You'll need Overgrowth installed through Steam. Lichenthrope uses your copy for the levels, characters, animations and sounds. It carries forward Overdone’s campaigns, Arena, Survival, PvP, split-screen and multiplayer features.

Building from source takes one Lichenthrope checkout. [The build guide](DEVELOPMENT.md#build-from-source) covers both platforms.

To change renderers, go to **Settings → Screen → Renderer** and restart. Use Vulkan for ray tracing.

## Wolfire Survivors

Choose **Survival → Wolfire Survivors** for a continuous fight. Take a level upgrade when you have room to breathe. Bosses arrive every five minutes by default and drop instant upgrades. Enemy weapons sell for coins after 30 seconds out of enemy hands. Press **G** or controller **Y** to shop during the fight.

**Levels** also works in other modes, alongside the coin shop where available. Take Luck now and your next choice benefits, even if you earned both levels in one fight. Replays and saves preserve the choice on screen, queued levels and the Director’s next order.

## The same fight from the same inputs

A match runs at **120 simulation ticks per second**, independently of how often your screen redraws. Given the same starting state, seed and human inputs, each computer can work out what the fighters do, where a thrown spear lands and how the bots react. The game checks that those results agree.

That shared timeline powers both online play and replays. You'll want matching game builds, data and gameplay mods. A change to a combat script can change the outcome of a fight.

## Play online

Choose **Play → Open to online players** and have friends use **Join**. Each computer runs the fight, including the bots, from a shared timeline of player inputs. The game can roll back a few ticks to correct a prediction. If the simulations disagree, a warning appears on screen.

Enable **Allow latecomers** to let a friend catch up while the match continues. Split-screen players can join together. You can also use the lobby to edit a map or watch a replay together. **Command Link** is still available for direct invitations with a fixed roster.

## Rewind a fight and change it

Watch a fight from the other player's perspective, orbit a bot or fly out over the battlefield. Slow it down, step through a counter frame by frame or jump back to the start of an encounter. Local checkpoints keep the game from having to replay the whole match each time you seek.

- **Take over** a paused solo replay just before the kick that killed you. Try a different move and keep both versions of the fight.
- **Watch together** with **Play → Game → Replay**. Choose your last match or a save slot and press **Watch**. Guests automatically keep a copy in `Replays`. Everyone controls their own camera. The host can share playback controls so a friend can rewind a moment for the whole group.
- **Resume a saved timeline** with the original match setup and player inputs. You can also watch how you got there.

See the [play guide](overgrowth/PLAY.md) for controls and setup. The [technical guide](DEVELOPMENT.md) covers builds, recording formats, networking options and verification.

## Credits

The port contains code derived from Wolfire Games LLC’s Overgrowth and the Overgrowth Online and Overdone projects. See [Apache License 2.0](LICENSE). The altered Bullet physics code is derived from Bullet 2.89 by Erwin Coumans and contributors, including GImpact by Francisco Leon Najera, under the [zlib license](overgrowth/BULLET-LICENSE.txt). The [script compiler](overgrowth/language/LICENSE) and [virtual machine](overgrowth/src/script_vm/LICENSE) are altered versions of Andreas Jonsson’s AngelScript 2.32. The separately installed game assets retain their original licenses.
