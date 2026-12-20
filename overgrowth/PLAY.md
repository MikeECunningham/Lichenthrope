# Lichenthrope for Linux

Keep `lichenthrope-client`, `Data` and the libraries in this folder together. The game reads the original art, music and levels from a local Steam installation of Overgrowth. It keeps its own settings, saves and replays in `$XDG_DATA_HOME/Lichenthrope`, normally `~/.local/share/Lichenthrope`.

Launch `lichenthrope-client`. If the Steam library is on another drive and the game cannot find it, run the following from this folder with your installation path.

```sh
./lichenthrope-client --game-data "/path/to/steamapps/common/Overgrowth"
```

## Playing

- **Play** opens a local lobby. Pick a game and mode, set options and choose a map. Add controllers and bots as needed. Use **Load game** to reopen a save.
- For friends on other computers, choose **Play → Options → Hosting options → Open to online players**. Guests choose **Join** and enter your address or select a saved host. The lobby uses QUIC over UDP. Use matching Lichenthrope builds on every computer. Starting without remote players closes the listener. You can reopen it from **Pause → Open to online players**.
- For a fixed roster with prediction and rollback, enable **Command Link** in Hosting options, then choose **Invite players**. Guests use **Join → Command Link**. Agree on the number of seats and use matching game builds, data and gameplay mods.
- Turn on **Settings → Game → Performance HUD** for FPS, frame time and average network traffic. **Net avg** shows total traffic on this computer with incoming and outgoing rates in kbit/s.

## Watching together

Select **Play → Game → Replay**. Pick a recording, then choose **Watch**. **Remotes** lets you open the lobby to online viewers and grant playback controls to individual players. Only the host controls the timeline by default. Every viewer can move their own camera. Lobby bots sit out playback.

Each computer needs a matching recording and game data. Copy the `.lct` file into its `Replays` folder, then select **Refresh recordings**. File names can differ. The host sends playback controls and timing updates. Cameras stay local.

| During playback | Keyboard and mouse | Controller |
| --- | --- | --- |
| Pause or play | K or P | A |
| Back or forward five seconds | Left / right arrows or J / L | D-pad left / right |
| Slower or faster | Down / up arrows or minus / equals | D-pad down / up |
| Step one tick | Comma / period | |
| Toggle the pointer and clickable controls | Tab, or hold Alt temporarily | |
| Scrub with the pointer | Drag the timeline | |
| First / last frame | Home / End | X for first frame |
| Orbit the target | Move mouse, or middle-drag with cursor visible | Right stick |
| Fly freely | W A S D | Left stick |
| Ascend / descend | Space / Ctrl | RB / LB |
| Fly faster | Hold Shift | Click L3, resets when the left stick centers |
| Return to target, then cycle next / previous | Left / right click outside controls | Right / left trigger |
| Show or hide the bar | H | Y |
| Play from a paused tick when alone | T | View / Back |
| Ask to leave, then confirm | Esc, then Enter | B, then A |

A player’s camera follows their recorded view until you turn 2.25° in one motion. Small movements separated by 0.3 seconds of rest do not accumulate. Orbit keeps following their position. Panning detaches the camera and the listener. You hear sounds from the free camera without the previous character’s wind noise. A bot starts in orbit, so cycling from there goes straight to the next target.

## Trying a different move

When watching alone, pause and step to the moment you want to change. Choose **Take over** or press **T** or **View** to start a new branch. **Load game → Replays** also lets you take over from the end of a recording or host an eligible saved party.

Keep the `.lct` files in `Replays` with your saves. To watch one on another computer, copy the recording to that computer’s Lichenthrope `Replays` folder. Keep the same mods available. The game caches checkpoints every ten seconds of simulation by default and rebuilds them locally when needed. Use the same game and timeline version on every computer.

If Command Link reports a mismatch, the two simulations have diverged. Recording stops at the last confirmed history. Check the game version, mod versions and data on both machines before starting another game.


## Checking a replay with software arithmetic

If the folder includes `lichenthrope-software`, it can independently check a recording made with the normal game. Open a terminal in the game folder and run

```sh
./lichenthrope-software --verify "/path/to/recording.lct" --disable-rendering --step-batch 11
```

Use the same game data and mods as the original session. A successful check reports the number of ticks with matching observations. The software build takes longer because it evaluates game and physics arithmetic with integers. Use `lichenthrope-client` for normal play.
