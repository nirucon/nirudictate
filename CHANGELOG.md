# NIRUDICTATE 0.7.0 (2026-12-12)

Nirufont via NIRUKIT 0.11.0; old fonts remain the fallback. The text is
drawn in Nirufont Mono (NIRUKIT's font pattern: Nirufont Mono,
JetBrainsMono Nerd Font, JetBrains Mono, DejaVu Sans Mono) when Nirufont
is installed; without it the app looks as before. A `font_path` the user
set still wins.

- The panel and the overlay use Nirufont Sans (SemiBold for bold) and
  Nirufont Mono when Nirufont is installed; otherwise the fonts tried
  before (Ubuntu, Noto Sans, DejaVu, Liberation) are used as before. A
  font set in the NIRUX appearance still wins.

# NIRUDICTATE 0.6.0

The suite's key standard and look from NIRUKIT 0.6.0 (`nirukit::keys`,
`nirukit::look`) in the control panel; needs NIRUKIT 0.6.0. The service,
the overlay, the confirmation boxes and every shortcut (Ctrl+Alt+Space,
Shift+Alt+Space, Super+Alt+Space) are unchanged.

- The panel: `?` and `F1` open a help overlay with the panel's keys, drawn
  from the same key table the keys are dispatched from, in the panel's
  colours. In a text field `?` types and F1 shows the keys; while a
  shortcut is being recorded every key goes to the recorder. `Esc`, `?`,
  `F1` or a click outside closes the overlay.
- `Ctrl+Q` and `Ctrl+W` close the panel (also from a text field, where
  they did nothing). `Esc` also answers No to "delete this model?" and
  "clear the history?". `PgUp` and `PgDn` scroll as before (also with Shift).
- HiDPI: besides `NIRUDICTATE_SCALE` and `Xft.dpi`, the panel follows the
  suite's scale setting (`NIRU_UI_SCALE`, `ui_scale` in
  `~/.config/niruwm/appearance.toml`); without them nothing changes (checked:
  the panel is the same size as in 0.5.0 at Xft.dpi 96 and 120). A
  `NIRU_UI_SCALE` that is not a number is ignored. `NIRUDICTATE_SCALE`
  still wins over everything.
- Errors read "Could not start the service: REASON" (also "download the
  model", "delete the model"), and a failed save "Could not save the
  settings: REASON" instead of "Not saved: REASON".

# NIRUDICTATE 0.5.0

Built on NIRUKIT, the shared toolkit of the NIRUX GUI apps: a fix there now
reaches the panel and the overlay too. Same look, same keys, same
behaviour; the recognition pipeline, the microphone, text insertion and
the shortcuts are untouched.

- **The panel** uses NIRUKIT's X11 window (MIT-SHM, the keyboard map,
  cursors, the clipboard) and draws each frame tile by tile into a 1 MiB
  shared segment with NIRUKIT's canvas and text (mapped font files instead
  of read ones, cached glyphs). Its own immediate-mode UI and event loop
  stay.
- **The overlay** is NIRUKIT's overlay window and picture: the same pill,
  shaped without a compositor and translucent with one, with its atoms,
  the pointer and the monitors asked for in fewer round trips.
- The built-in theme colours come from NIRUKIT (the same table as NIRUWM).
- `nirudictate --golden STATE`: a test hook that shows one overlay state
  (a still level meter, a stopped clock) for golden images; no service,
  microphone or model.
- Measured on othala in a private Xvfb, release builds, medians of 20
  interleaved starts against 0.4.0: panel first frame 7.1 to 4.8 ms, panel
  memory 13.6 to 9.0 MB (9.3 MB after every tab), overlay first frame from
  the start of the process 1.5 to 1.1 ms (shaped) and 1.2 to 0.9 ms (with
  picom), the idle service about 6.4 to 6.6 MB (the same 460 kB of its own
  memory; the rest is the binary's pages), binary 5.69 to 5.74 MB (+1 %).
- 96 golden images (every overlay state shaped and composited, every
  panel tab, the service idle, an open drop-down list, the narrow layout,
  in three themes) are pixel for pixel the same as 0.4.0.

# NIRUDICTATE 0.4.0

The control panel without a GUI framework: fast and light like NIRUFM and
NIRUTERM.

- **The panel is drawn in software on X11** (x11rb, its own small UI, MIT-SHM)
  instead of eframe/egui with OpenGL. First frame in 7 to 19 ms instead of
  about 90 ms, 13.5 MB of memory instead of 114 to 120 MB, and a 5.7 MB
  binary instead of 11.7 MB. eframe, egui, winit and glow are gone; no OpenGL or
  libxkbcommon is needed.
- **Everything works as before**: every tab, setting, button and text field,
  the shortcut recorder, model downloads with progress, the microphone test
  with its level meter, copying the last dictation or a history entry, the
  narrow layout with tabs at the top, the live NIRUX/Omarchy theme, one
  window only, `nirudictate settings TAB`. The look and the proportions are
  the same; headings are now bold.
- **No polling**: the panel asked the service for its status every second;
  now it follows the service's `_NIRUDICTATE_STATE` root property and the
  window focus, and asks every 200 ms only while a dictation runs. Idle, the
  panel and the service use no CPU at all.
- The shortcut recorder accepts **Super** (the voice command default is
  Super+Alt+Space), and text fields compose dead keys (é, ü).
- Numbers such as "keep the last N dictations" can be dragged, scrolled or
  clicked and typed; sliders also follow the mouse wheel.
- The overlay uses the system font (it carried egui's font before).
- Fix: the service could miss an X event (such as the key release that ends
  push-to-talk) that arrived while it waited for a reply from the X server;
  it now handles queued events before it sleeps.
- `tests/xvfb.sh`: an end-to-end test of the panel in a private Xvfb.
- The recognition pipeline, the files, the settings and the command line
  are unchanged.

# NIRUDICTATE 0.3.0

Voice commands: control the desktop by voice, in Swedish or English.

- **Super+Alt+Space** listens like the other shortcuts (tap and speak, it
  stops after a pause; or hold while you speak). What you say is matched
  against a fixed list of desktop commands and run: "öppna terminalen",
  "open the browser", "gå till arbetsyta tre", "move the window to workspace
  2", "lås skärmen", "höj volymen", "take a screenshot", "slå på nattljuset",
  "anteckning köp mjölk", "sök efter väder", "öppna Spotify" and more
  (`nirudictate command list`).
- **Deterministic and local.** A table of phrase templates in both languages
  (no language model): politeness and fillers are ignored, numbers work as
  words, digits and ordinals, common Whisper mishearings are handled, and
  English speech that KB-Whisper wrote in Swedish still matches. A phrase
  must match as a whole; when in doubt nothing runs and the overlay says
  "Förstod inte: …" / "Not understood: …" with the error sound.
- **Only fixed actions**, each one program with fixed arguments, never a
  shell: NIRUWM actions through `niructl do` (terminal, browser, workspaces,
  move window, close, fullscreen, float, layouts, lock, launcher, search,
  window jump, quick note, overview, next/previous screen), `niructl
  nightlight` and `niructl dnd`, volume, mute and microphone, brightness,
  `playerctl` media keys, `nirushot` screenshots, notes with
  `nirulauncher --note --stdin`, web search with `nirulauncher --search`, and
  any installed program with `nirulauncher --apps --query X --launch-best`.
  "Browser" is always NIRUWM's browser setting.
- **Dangerous commands ask first**: close window, suspend, restart, shut down
  and log out show a themed box; Enter runs, Esc cancels, and it is dropped
  after 15 s, never run by itself (`[command] confirm_dangerous`).
- The overlay shows **CMD** while listening and what runs, in the language
  that was spoken ("Öppnar terminal" / "Opening terminal").
- Whisper gets a short hint with the command words and the programs you start
  most from NIRULAUNCHER (`[command] app_names`).
- **Both languages**: the dictation language's model listens first; when its
  text matches no command and the other language's model is installed, the
  same audio is tried with that one (`[command] language = "both"`, the
  default; also `dictation`, `sv`, `en`, `auto`).
- **Near misses**: when nothing matches word for word, one misheard word
  (a letter or two off, a vowel, a split compound) may still match when the
  words around it match exactly.
- **Older NIRUWM or NIRULAUNCHER**: the command says "Update NIRUWM" or
  "Update NIRULAUNCHER" in the overlay; lock screen and layouts fall back to
  the older `niructl lock` and `niructl layout`.
- New `[command]` settings (`enabled`, `key`, `confirm_dangerous`,
  `language`, `app_names`) and a **Voice commands** tab in the panel. 0.2
  config files load unchanged.
- New CLI: `nirudictate command [status|toggle|list|file|confirm]` and
  `nirudictate command --dry-run "TEXT"` or `--dry-run --file A.wav …`
  (with `--language`, `--no-prompt`, `--json`) to test without a
  window manager.
- `doctor` checks the command shortcut against XKB layout switches
  (`grp:win_space_toggle`, `grp:alt_space_toggle`) and NIRUWM's key bindings
  (all three shortcuts), and whether `niructl do`, NIRULAUNCHER's new
  options, `playerctl`, `wpctl` and `nirushot` are there.
- The cheat sheet file (`keys.d/nirudictate.toml`) lists the command key.
- Live state: `state.json` gains `"target":"command"` while listening for a
  command (still `version: 1`); `status --json` gains a `command` object.
- The log names the command ("voice command: workspace 3"), never what was
  said.

# NIRUDICTATE 0.2.1

- **Cheat sheet registration.** The service writes
  `~/.local/share/niru/keys.d/nirudictate.toml` (`$XDG_DATA_HOME`) from the
  shortcuts it really uses, each time it starts or reloads its settings. NIRUWM
  0.18's cheat sheet (Super+/) lists them under *Dictation* and flags clashes.
  The agent key is listed only while agent mode is on and opencode is
  installed. The file is rewritten only when it changes.
- Keys are written in NIRUWM's `[[keys]]` syntax; a key NIRUWM has no name for
  (Insert, Home, …) is left out instead of making the file invalid.
- `uninstall.sh` (and `nirux extras uninstall nirudictate`) removes the file.
- Tests: key syntax, file content per setting, write mode; a shell test that
  uninstall removes the file and leaves other programs' files.

# NIRUDICTATE 0.2.0

Agent mode: talk to [opencode](https://opencode.ai).

- **Shift+Alt+Space** records like the dictation shortcut (tap to start, it
  stops after a pause or a second tap; hold to talk), transcribes locally,
  and sends the text to opencode instead of pasting it.
- A small themed **confirmation box** shows the text and **sends it by itself
  after 2 s**; **Enter** sends at once, **Esc** cancels (nothing is sent).
- Delivery goes through opencode's **server API**: NIRUDICTATE starts its own
  `opencode serve` on 127.0.0.1 with a random password that travels only in
  the environment. No keystrokes are injected and the message never appears
  in a command line.
- **One ongoing conversation**, kept across restarts
  (`~/.local/state/nirudictate/agent.json`). A **quick double tap** of the
  shortcut, **Start a new conversation** in the panel or
  `nirudictate agent new` begins a new one.
- The opencode TUI runs attached to that server in a terminal (kitty,
  alacritty or xterm) that always lives in **NIRUWM scratchpad 9**
  (Super+Alt+9). It is started when it is missing and shown on top with each
  message. Closing it stops its server. Needs NIRUWM 0.17.9 (`niructl
  scratchpad send N --window ID`); older window managers get a normal window.
- opencode's **default agent** unless `[agent] agent` names one; permissions
  are never auto-approved (no `--auto`). Working folder `~` by default.
- Both **opencode 1.x** (yargs CLI: `serve`, `attach --session`,
  `/session/ID/prompt_async`) and **2.x** (`--server`, `--session`,
  `/api/session/ID/prompt`).
- **Without opencode** the agent shortcut is not grabbed; `status`, the panel
  and `doctor` say so.
- `doctor` warns when the agent shortcut clashes with an XKB layout switch
  such as `grp:alt_shift_toggle`, and checks opencode, the folder and the
  agent shortcut grab.
- New panel tab **Agent mode**; new `[agent]` settings (`enabled`, `key`,
  `directory`, `agent`, `confirm_seconds`, `double_tap_new`, `terminal`,
  `opencode`). 0.1 config files load unchanged.
- New CLI: `nirudictate agent [status|toggle|new|show|send|file FILE.wav]`.
- The overlay shows **AI** (and **NEW AI** for a new conversation) while it
  records for the agent, and "Sending to opencode…".
- Live state: `state.json` gains `"target":"agent"` during an agent
  dictation (still `version: 1`; NIRUBAR 0.18.90 shows `● AI`). `status
  --json` gains an `agent` object.
- Speaking the reply aloud (Piper TTS) is left for a later release.

# NIRUDICTATE 0.1.0

First release: local speech-to-text dictation for the NIRUX desktop (X11).

- Press **Ctrl+Alt+Space** anywhere: a short tap starts recording and it stops
  by itself after a pause (or tap again); hold the keys while speaking and
  release to insert (push-to-talk). Toggle-only and hold-only modes too.
- **Swedish by default** with KBLab's KB-Whisper models; English with
  OpenAI Whisper (whisper.cpp). Everything runs on this computer with
  whisper.cpp; the network is only used to download a model, which is
  checksum-verified.
- The text is pasted into the focused window (Ctrl+Shift+V in terminals,
  Shift+Insert in xterm/urxvt) and the previous clipboard, including images
  and rich text, is restored. Typing with XTest is the fallback and an
  option; å, ä, ö and any other character work on every keyboard layout.
- A small themed overlay at the bottom of the screen shows a level meter and
  the time while recording, and an animation while transcribing.
- Control panel (`nirudictate settings`): status and microphone test, models
  with download/delete and a hardware-based recommendation, shortcut and
  mode, output, vocabulary, history and advanced settings. It follows the
  NIRUX theme live.
- Vocabulary list passed to the model as a hint; optional local history
  (mode 0600, retention limit, clear all).
- Resource-lean: idle service at 0 % CPU with no timers and a few MB of
  memory; the microphone is open only while recording; the model loads while
  you speak and is unloaded after 10 idle minutes; transcription runs at low
  priority with a bounded number of threads.
- Live state for status bars (`$XDG_RUNTIME_DIR/nirudictate/state.json` and
  the root property `_NIRUDICTATE_STATE`), used by NIRUBAR's `dictation`
  module. Start/stop/done/error sounds through `nirux sounds`.
- CLI: `start`, `stop`, `toggle`, `cancel`, `status [--json]`, `language`,
  `models list|recommend|install|delete|verify`, `transcribe`, `bench`,
  `doctor`.
- Prebuilt x86_64 binaries for glibc 2.35+ (Debian 12/13, Arch, Void) with
  two whisper.cpp engines: AVX2/FMA and a baseline for older CPUs, picked at
  start-up.
