# Network play

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

Lichenthrope supports two ways to start a match. The in-game lobby negotiates a common recording and assigns seats for you. The command-line options let you specify a UDP mesh directly. All machines run the same simulation.

Use a **trusted LAN or private network** with direct connectivity between peers. The lobby and gameplay protocols provide no authentication, encryption, anti-cheat service, relay or NAT traversal. The host supplies simulation data and script bytecode. Only connect to hosts you trust. Everyone needs the retail assets installed locally to display the game.

## Host or join from the menu

1. Choose a game and open **Tab → Setup** to select a map, local profiles, bots and rules. Set the local player count before hosting or connecting. Split screen assigns the second seat to a gamepad. Story campaigns reserve seats 1–32 for party members, with up to two local players per machine. Sandbox is local.
2. Press **F3** and select **Host new**. The default TCP lobby port is 32570. The host can choose IPv4 or IPv6 and a different port. Each machine also reserves a temporary UDP port for direct gameplay.
3. Guests use **F3 → Connect** with the host’s hostname or IP. For a nondefault port enter `host:port` or `[IPv6]:port`. **Save host** stores the address and an optional label in `hosts.json` beside the local profile catalog. Clicking a saved name connects. **Refresh** checks each visible host in the background and displays the mode, human count, slot policy and elapsed connection time. The probe leaves the roster and readiness unchanged.
4. **Auto slots** fills vacant human seats first and adds seats as needed. **Open slots only** requires enough free human seats for everyone on a joining machine. Use **Add slot** with **As bot** checked to create an AI player. Click a bot’s name to open that seat, or **Set bot** to close an opening. Select two human slots to exchange who controls those units. **Kick** removes a machine and frees all its seats. Team and race controls support both mouse buttons. **XP+** enables the progression handicap, which grants XP on death.

   Each bot can inherit both skill and tactics from the lobby or select them separately. **Mode** uses Casual skill for Survival and Hardcore elsewhere. PvE bots rely on personal perception. PvP teammates share sightings, subject to assignment constraints. Story guards and hostile waves keep their own AI.
5. Each guest machine selects **Ready**. Any roster or delay change clears guest readiness. Once all human seats are filled and ready, the host selects **Start game**. The host sends the resolved timeline over TCP. Guests verify the recording, starting state, rules and seat assignment before the host releases the group into UDP gameplay. Setup and save files stay on the host. A copied timeline includes its compiled scripts, map collision data and command history.
6. **F5** records the confirmed prefix. Guests do not need a copy of the host’s save. Use distinct save destinations when running multiple clients from the same directory.

## Continue a save or change who is playing

Choose **F2 → Host saved game** from the main menu. A solo recording with eligible bots can become a network game. A story with a living leader and no spare seats can also create a guest slot beside the leader. Training uses its original roster. Leave at least one seat for a remote guest after assigning local controllers. If all remaining seats are bots, choose **Open slot** beside a bot before the guest connects.

In a saved or reopened lobby, **Set bot** gives an empty player seat to the AI. Occupied seats and the first slot cannot be toggled. Use **Kick** to free a departing machine’s seats. Reassignment uses original player and bot IDs. Story guards, wave enemies and newly spawned characters are excluded. Each character keeps their team, race, upgrades, name, outfit and gear finishes. Fill every open seat and have guests ready up before selecting **Continue game**. The handover is recorded at that checkpoint so earlier replay controls stay intact.

During a menu-launched network game the host can press **F10** to reopen the lobby at the last confirmed tick, whether everyone is still connected or a machine has dropped out. This works without a disk save. The game keeps local seat assignments, input delay and the command history up to that tick. Predicted frames after that point are discarded.

Guests can press **F10** after the interruption notice to reconnect to that lobby. If a guest already quit, the usual **F3 → Connect** works too. Check remote seat ownership before everyone readies again. The host can swap the returning participants or assign replacement guests to existing slots. The game resumes after a new timeline handshake. Active simulation uses a fixed roster.

**Escape** returns to the connection screen without opening a recovery lobby. A lost host process still needs an earlier disk save.

When hosting through **F3**, each profile contributes one selected outfit per race, a tint and a finish per equipment category. The host records those selections under the character’s ID. Only known catalog entries can be selected. The receiving machine resolves its own installed artwork. No asset paths, textures, wallets or reward histories are sent. Cosmetic metadata stays out of simulation checksums. Command-line mesh sessions use the default appearances unless resuming a recording.

By default a resumed lobby assigns the recorded host character to the first local player. Shared XP and host controls belong to that character. Swapping their seat also transfers control of the character and its privileges. For the options pages, progression and gamepad navigation see [Playing Lichenthrope](CLIENT.md).

## Direct command-line connections

### Two machines

Start each command in a separate terminal from the project directory after building the client. Replace the loopback addresses with the actual addresses for different machines. For IPv6, use bracketed addresses. A hostname must resolve to an address in the same family as the local bind address.

```sh
target/debug/lichenthrope-prototype --mode Ctf --host --bind 127.0.0.1:32571 --peer 127.0.0.1:32572 --save host.ltln
target/debug/lichenthrope-prototype --mode Ctf --bind 127.0.0.1:32572 --peer 127.0.0.1:32571 --save guest.ltln
```

Both commands should specify the same seed, map, mode, rules, input delay and split-screen options. By default, seat 1 belongs to the host, seat 3 to the guest. Add `--split-host` on both commands to give seat 2 to the host's local controller, `--split-guest` for seat 4 on the guest, or `--split` for both. In Campaign, guest seats immediately follow the host seats, starting at 2 or 3. Sandbox is local.

### More machines

The example [party file](../examples/party.json) assigns four humans to three machines. Its first machine uses split screen. Array indices start at zero. Run each line in a separate terminal.

```sh
target/debug/lichenthrope-prototype --party examples/party.json --node 0 --mode Hill --save hill0.ltln
target/debug/lichenthrope-prototype --party examples/party.json --node 1 --mode Hill --save hill1.ltln
target/debug/lichenthrope-prototype --party examples/party.json --node 2 --mode Hill --save hill2.ltln
```

Seat numbers are positive actor IDs. Assign every human exactly once. For a custom team layout use the same `--preset` on all machines. An unclaimed bot seat stays a bot. The client handles one or two players on each machine. The format caps the group at 32 seats. A mesh sends to every other machine and waits for the slowest one, so the format limit is not a performance guarantee.

### Saving and resuming from the command line

Press F5 on one machine to record the **confirmed** prefix. The final predicted frames can change, so they stay out of this save. Copy that one file to all participating machines and start with the same seats. For example, for the three-machine game above, each machine runs the following command with its own node index.

```sh
target/debug/lichenthrope-prototype --party examples/party.json --node 0 --resume hill0.ltln
```

`--resume` uses the recorded rules, programs, roster, map and RNG seed. You can move a human seat to a different machine by agreeing on a new party file. The same seats must remain human. The recording's previous commands and checkpoints remain available. New input starts after the configured delay. Save to a distinct file on each machine if testing in the same folder.

## Protocol

- The handshake checks the starting state and ordered ownership, protocol version and delay. Local socket addresses and nonces stay outside the causal state.
- Input delay defaults to two 120 Hz ticks. Choose `--delay 0` through `--delay 12`. The first delayed frames contain neutral input.
- Each machine sends up to 12 consecutive frames at a time. It repeats recent history, retries from the oldest missing frame, and packs consecutive equal frames as a run. Bots never send commands.
- Unknown remote input carries forward movement, aim, sustained jump, crouch and guard. One-shot actions require an actual command. A difference triggers a rollback to the first incorrect tick and a replay to the current tick. Prediction stalls after 96 unconfirmed ticks. The link keeps exchanging packets so it can catch up.
- The scoreboard shows a smoothed round-trip estimate for each remote machine. It includes time waiting for the next packet. Latency samples have no effect on simulation, saves or replays.
- Every 120 ticks each peer exchanges a BLAKE3 checksum for a confirmed state. It repeats the heartbeat until acknowledged. Set `LICHENTHROPE_DESYNC=crash` to panic, `warn` for a persistent red HUD warning and log output, or `log` for stderr only. The default is `warn`. The check detects divergence. It cannot elect an authoritative state or repair an actual desync.

A predicted win stays provisional while commands are missing. The peers keep exchanging commands so a late dodge or counter can reverse the result. Once confirmed, they trim speculative ticks after the winning frame, freeze simulation and exchange one last checksum even if the final second is incomplete. Keep both clients open until their sync counters reach the result tick. The gameplay protocol is version 7 and the lobby handshake is version 3. Use the same build on every machine.

Command-line sessions use the same confirmed save format. Restart from a common save after a disconnect. Escape closes a command-line network session.
