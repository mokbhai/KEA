# Changelog

All notable changes to this project will be documented in this file.

The format is based on Keep a Changelog and the project follows Semantic Versioning.

## [0.5.12] - 2026-12-29

### Added

- Parakeet TDT Ultra (25 languages): a further-trained Parakeet v3 that makes fewer mistakes on meeting audio, at the same size and in the same languages.
- Kitten Nano v0.8 (US English): the new default voice, 31 MB and faster than v0.2, with the same eight voices under the same names.

### Changed

- Parakeet TDT v3 and Kitten Nano v0.2 are no longer offered for download, because Ultra and v0.8 replace them. Copies you already downloaded keep working and can still be removed.

## [0.5.11] - 2026-12-29

### Fixed

- KEA no longer quits unexpectedly while a rewrite is in progress or when a meeting reports an error. The on-screen overlay was being moved from a background thread, which macOS stops the app for.
- Meeting transcripts no longer turn into unrelated text after the first half-minute when you use a Bluetooth headset. When a call app switched the headset to its hands-free mode, its microphone changed sample rate and KEA kept reading the audio at the old rate. KEA now follows the rate the microphone actually delivers.
- Parakeet TDT v2 and v3, Kokoro multi-language v1.1, Matcha LJSpeech and the speaker model used for meeting voices download again. Their publisher re-uploaded the files, and KEA rejected the new copies as corrupt.

## [0.5.10] - 2026-12-22

### Changed

- Read aloud starts speaking after the first sentence instead of after the whole selection. The rest is made while the first sentences play. Local voices hand over each sentence as they finish it; the macOS and OpenAI voices are asked for a few sentences at a time.
- Read aloud and the assistant's spoken answers no longer read Markdown symbols. Bold, headings, bullets, links, quotes and table bars are dropped and only the words are spoken; a link reads as its text, not its address.
- The local voice stays loaded for three minutes after a read, so reading several selections in a row does not reload it each time.

## [0.5.9] - 2026-11-13

0.5.8 was a beta, so this release also carries its changes.

### Added

- Retry a meeting's notes when generation fails, or regenerate them after a meeting ends, from the meeting's Summary tab.

### Changed

- Every AI request now sends its instructions as a system prompt and the conversation as separate user and assistant messages. This covers rewrite, dictation clean-up, meeting notes and chat, the assistant, and the local API's `/v1/chat/completions`. Anthropic requests use its top-level `system` field; OpenAI-compatible requests put the system message first.

## [0.5.7] - 2026-11-10

0.5.5 and 0.5.6 were never published, so this release also carries everything listed under them.

### Changed

- History is redesigned. It shows your saved text in one list, with tabs for All, Dictation and Rewrite, and an Activity log tab that lists every run of every feature.
- The Enable switch on each feature page sits directly under the page title, with a one-line description of the feature beside it, instead of above the title.
- Every page uses the same headings, spacing and grouped rows, so settings look and line up the same way throughout the app.
- App profiles shows what a rule changes underneath what it matches, and "New rule" is beside the heading.
- Transcribe lists recent files as plain rows, with a quieter Delete.
- Permissions in General says "Allowed" for a permission you have granted, and only offers Request for one you have not.

### Fixed

- The Usage and App profiles tables fit the window at its default size. Their Edit and Delete buttons used to be pushed off the right edge.
- The Python example under "Using the API" no longer runs off the edge of the page.

## [0.5.6] - 2026-11-10

### Changed

- Presets are gone; styles are the one way to choose how KEA rewrites. Write your own under Rewrite → Your styles (a name and an instruction), then pick it from the Style menu like Improve or Concise. Your saved presets became styles, except one whose instruction was just "None". If a preset was selected, its style is now selected. An app rule that used a preset now uses the style.
- A custom style uses the Rewrite AI. The per-preset AI choice was removed; an app rule can still name its own AI.
- Deleting the style you have selected switches you back to Improve.
- The local API and `kea://` links take `style` (a built-in name or a custom style id). `mode` still works for built-in names. `preset` and `preset_id` are refused with an error that names `style`. `kea rewrite` takes `--style` instead of `--preset`.
- "Audio refinement" is no longer in the style menus; it is only used internally by dictation.

### Fixed

- The popup no longer logs a "drifted" warning each time it appears after being hidden. Being hidden between uses is normal, and the false warnings would have buried a real one.

## [0.5.5] - 2026-11-10

### Added

- Turn any feature off. Rewrite, Dictation, Meetings, Transcribe, Read aloud and Assistant each have an on/off switch at the top of their page, and all six are listed in General. A feature that is off has no shortcuts, and the local API refuses it. Its settings are kept for when you turn it back on.
- Stop read-aloud halfway. Press the read-aloud shortcut again, press Esc while it is speaking, or click Stop on the Read aloud page. Esc is only taken while audio is playing, and "Stop with Esc" turns that off.
- AI pickers list each provider's models. Choose a provider and a model in one click, search long lists, and see the model in use without opening Advanced. Providers you have not set up are grouped under "Not set up".
- The command-line tool installs from General with the normal macOS password prompt, instead of failing with "Permission denied".

### Fixed

- Dictation no longer loses your words. Pressing the shortcut again while the last dictation was still being transcribed used to record nothing ("Input sample buffer was empty"). It now records normally, and back-to-back dictations type in order.
- If AI clean-up fails (for example the provider is busy or over its limit), your raw transcript is typed instead of nothing.
- Every dictation is saved to History before KEA tries to type it, so a paste that fails can be copied from History. A failed paste also leaves the text on the clipboard.
- Entries left as "started" by a crash or a quit are closed as "interrupted" the next time KEA opens.
- The assistant's "Listening…" no longer appears next to the dictation popup after an assistant session has ended. The popup now shows one thing at a time.
- The popup re-checks its position and visibility every time it appears and rebuilds itself if it has gone missing, and it logs its state so a case where it still disappears can be traced.
- The Logs page shows the log. It was looking for a file name the logger never writes.
- kea://open/assistant and kea://open/usage open those pages.

## [0.5.4] - 2026-11-02

0.5.3 was never published (its Linux build failed), so this release also carries everything listed under it.

### Added

- Hold the middle mouse button (the scroll-wheel click) to dictate. Hold it for a moment to start recording, and let go to transcribe. A normal middle-click still does what it did before, and double middle-clicks never lock the microphone on. A middle press also ends a locked recording.
- The scroll button has its own switch, "Hold the scroll button to talk", in Settings → Dictation, separate from "Hold to talk" (⌥⇧). Turn on either one or both. Until you change it, it follows "Hold to talk".

### Fixed

- Voice separation no longer turns a few people into many. When a meeting stops, a "person" heard for only a few seconds is folded into the voice they sound most like. Before, one call with three people listed eight. On recorded test meetings with four people, it now finds three to six instead of seven to fifteen (#27).
- The Linux build works again on GitHub's new Ubuntu 26.04 runners.

## [0.5.3] - 2026-11-02

### Added

- Hold the middle mouse button (the scroll-wheel click) to dictate. It works like holding ⌥⇧: hold it for a moment to start recording, and let go to transcribe. A normal middle-click still does what it did before, and double middle-clicks never lock the microphone on. A middle press also ends a locked recording. Needs hold-to-talk turned on.

### Fixed

- Voice separation no longer turns a few people into many. When a meeting stops, a "person" heard for only a few seconds is folded into the voice they sound most like. Before, one call with three people listed eight. On recorded test meetings with four people, it now finds three to six instead of seven to fifteen (#27).

## [0.5.2] - 2026-10-26

### Added

- Meeting lines are now split where the speaker changes. A chunk with several people in it becomes one line per person, labelled "You" or "Person N", instead of being labelled as a whole by its loudest voice (#25).

### Fixed

- A meeting no longer stays "Processing" for good. Requests to an AI provider now time out after 5 minutes without a reply, so a provider that never answers ends the stop with an error instead of waiting forever.
- A meeting that was recording or being written up when KEA closed is finished at the next launch. Its notes and title are written from the transcript already saved, and it no longer stays "recording" in the list.
- Long meetings with voice separation no longer fall further and further behind. Audio is handed to the transcriber at most one segment length at a time, and when a chunk takes longer to process than it lasted, the next chunk skips the speaker-change search so the meeting catches up. Before, the chunks grew to several minutes each, and stopping took as long again.

## [0.5.1] - 2026-10-24

### Fixed

- Floating HUD now appears over full-screen apps and other Spaces on macOS. The overlay window is converted to a non-activating `NSPanel` with `NSWindowStyleMaskNonactivatingPanel`, `NSStatusWindowLevel`, full-screen auxiliary collection behavior, and `orderFrontRegardless` presentation, so the dictation pill and assistant indicator float over background apps and full-screen windows across all displays without stealing focus.
- Status popups now display in the floating HUD. Rewrite progress, Read-Aloud TTS state, dictation errors, and meeting notifications appear as auto-dismissing floating pills on the active display rather than remaining trapped inside the background settings window.
- System audio mixed segments in meetings are placed accurately from ScreenCaptureKit stream timestamps (#24).

## [0.5.0] - 2026-10-23

### Added

- A new Meetings page. Your meetings are listed beside the selected one, grouped Today / Yesterday / This week / Earlier and searchable by title or notes. It opens on the meeting being recorded, or else the newest, with its summary on screen. Each meeting has Summary, Transcript and Ask AI tabs. A recording shows live in the same place, Record and Stop sit in the header, and every meeting setting moved into a ⚙ panel.
- Ask AI about a meeting. Questions are answered from that meeting's notes and transcript, with `[mm:ss]` citations that jump to the line. Asking it to reshape the notes ("shorter", "email-ready", "only decisions", a translation) proposes a change you see side by side and Apply or Discard. Notes can also be edited by hand. Edited notes are marked, and Undo steps back to the notes as generated. The chat is saved with the meeting. Editing waits until a meeting has finished, because its notes are still being written until then.
- Meetings can tell participants apart by voice. Turn on "Separate speakers by voice" in the meeting settings (it needs the two speaker models, which it offers to download). The other side of a call is then labelled "Person 1", "Person 2", … as they speak instead of all being "Others". A room on one microphone is split the same way. When the meeting stops, every voice is regrouped at once, so a person split in two while recording becomes one, and a name you typed stays on its voice. Names said in the conversation ("Thanks, Dan") are proposed only when a quoted line backs them, marked as inferred until you confirm them, and never replace a name you typed. Action-item owners use these names. Voice data is kept in memory only and discarded with the meeting. Nothing is written to disk.
- An OpenAI-compatible local API for KEA's models. With the local API on, other apps and scripts can call `/v1/audio/transcriptions` (with optional `speakers=true`), `/v1/audio/speech`, `/v1/chat/completions` and `/v1/models`, so existing OpenAI SDKs and tools work by changing only their base URL. A separate "Allow localhost port" setting, off by default, serves it on `127.0.0.1:8765` for clients that cannot use the Unix socket. Requests from browser pages are refused, the token is required on every request, and the setting says plainly what the token allows. The port also brings the local API to Windows. The `kea` command gains `stt`, `tts`, `llm` and `models`, which work in pipelines (`git diff | kea llm "write a commit message"`).

### Fixed

- Transcripts no longer contain whisper's non-speech markers. `[BLANK_AUDIO]`, `[MUSIC]`, `(silence)` and descriptions such as `*Sounds of the wind*` were treated as text, so dictation typed `[BLANK_AUDIO]` into the document and the voice assistant could answer a gust of wind as if it were a question. Brackets and emphasis inside real speech are kept.
- Meeting action items no longer repeat. Each interim notes pass restated every task in new words, and each wording was stored as another row, so a long meeting ended with the same items several times over. The latest pass now rewords its rows in place and drops the ones it no longer lists. Items you ticked off, dropped or added yourself are left alone.
- Speaker labels in file transcription now work in installed builds. The app's diarization code sat behind a build feature that no build ever enabled, so every shipped version fell back to "no diarization runtime" even with the models downloaded. Speakers are also numbered in the order they are first heard, so a transcript no longer opens on "Speaker 2".

## [0.4.0] - 2026-09-28

### Added

- Voice assistant on ⌘⇧A: ask a question out loud and hear a short spoken answer, or have it run an action such as starting a meeting or rewriting the focused text. The chosen action is shown on the overlay, Escape silences a spoken answer without closing the session, and spoken and on-screen answers can each be switched off.

### Fixed

- Meetings now record the other participants through headphones on macOS. Builds never compiled in ScreenCaptureKit system-audio capture, so every meeting was recorded from the microphone alone (`capture_mode = mic_only`); it only picked up the call when the call leaked out of the speakers. macOS builds now include system audio, which needs Screen Recording permission, and link the OS Swift runtime that ScreenCaptureKit's bridge loads at launch.
- The Linux updater manifest points at the AppImage instead of the `.deb`. The bundler signs every updater-capable bundle it makes — deb, rpm and AppImage — and packaging took whichever signature `find` returned first, which is the `.deb`; `tauri-plugin-updater` can only install an AppImage on Linux, so v0.3.0's `latest.json` offered Linux clients an update they could not apply. The payload format is now chosen per platform rather than by directory order, and a signed set containing no installable format fails the release instead of publishing something unusable. Windows also stops publishing its MSI twice under two names.

## [0.3.0] - 2026-09-17

### Added

- Press-and-hold dictation on ⌥⇧: hold both modifiers anywhere to record, release either one to transcribe and type. Off by default, and switched on beside the dictation shortcut. A quick tap does nothing, and neither does holding ⌥⇧ as the modifier for another shortcut, so ⌥⇧+arrow still selects text by word.

### Fixed

- Dictation no longer reports success when it inserted nothing. macOS drops synthetic keystrokes from a process that has not been granted Accessibility, and `CGEventPost` reports nothing back, so a transcript could be recorded, transcribed and logged as `ok` while the focused text field stayed empty. Both synthetic paths now check Accessibility trust first and fail with the grant instructions.
- The dictation HUD now appears over full-screen apps on macOS instead of only on the desktop Space. `visible_on_all_workspaces` is the only lever Tauri exposes and it sets `NSWindowCollectionBehaviorCanJoinAllSpaces` alone, which covers ordinary Spaces but not a Space another app owns by being full-screen. The overlay's `NSWindow` now also carries `NSWindowCollectionBehaviorFullScreenAuxiliary` and sits at `NSStatusWindowLevel` rather than the floating level `always_on_top` gives it.
- Local model bundles install again on macOS. The archive extractor resolved each entry's parent directory but compared it against the staging path as `TMPDIR` spells it — and on macOS that path runs through `/var`, a symlink to `/private/var`, so the two never shared a prefix. Every ONNX bundle was rejected on its own first entry with `archive path escapes staging: <model>/`, which is the path-traversal guard firing on an ordinary top-level directory. This affected every Parakeet model and every local TTS voice; Whisper models download as plain files and were unaffected. The traversal and symlink rejections are unchanged and now have tests, as does the valid-archive path that never had any.
- A user-added AI provider is now actually used by the features that resolve it. The LLM request carried no provider, so the one registered OpenAI-compatible engine always read the built-in `local-llm` key — a custom provider failed every rewrite with "missing api key" even though its key was saved and its connection test passed. Rewrite, dictation refinement, meeting notes/titles, the rewrite preview and the voice preview all pass the bound provider through now. No stored keys need moving: they were always written and read under the provider id.

## [0.2.0] - 2026-08-03

### Added

- Floating dictation HUD overlay with a live waveform.
- Synthesized dictation cue sounds with an on/off setting.
- Rebuilt onboarding as a four-step setup wizard.
- Shared feature-page template across dictation, rewrite, meetings, and text-to-speech.
- Cancel control for in-flight model downloads, on both the engine picker and the Models page.
- Signed auto-update artifacts: releases now publish `latest.json` and a signed `.app.tar.gz` for `tauri-plugin-updater`.

### Changed

- Restyled the remaining application surfaces and completed an accessibility audit.
- Meeting transcription ends segments at a natural pause instead of on a fixed clock.
- Model downloads stream to disk instead of buffering, and the picker only offers engines the build actually ships.
- Release packaging builds the app once instead of building, cleaning, and rebuilding it.

### Fixed

- Added the missing Tauri v2 capability file. Without it the app resolved an empty ACL and rejected `plugin:event|listen`, so no `dictation:*`, `meeting:*`, or `model:download:*` event ever reached the frontend — which is what made a stalled model download unrecoverable.
- Model downloads recover from a dead connection: connect and per-read stall timeouts, a panic-catching wrapper so a task always emits a terminal event, and tracing at both boundaries.
- Calibrated palette tokens that failed WCAG 2.1 contrast in one or both themes, plus a regression test that reads the tokens straight out of `index.css`.
- Held modifier keys are released before the synthetic copy/paste during text injection.
- API keys are now actually persisted to the platform keychain.
- Provider connection tests report the underlying failure instead of a generic error.
- Capability defaults propagate resolver bindings correctly, and `delete_model` is hardened against unexpected input.
- Cross-platform CI: the Ubuntu keyring test skips where no credential store exists, and Windows pins the target to the static MSVC runtime (sherpa-onnx ships MT-only prebuilts, and whisper.cpp needs CMP0091 forced NEW before it honours the runtime variable).

### Security

- Updater artifacts are signed with an ed25519 key and verified by the client against the public key embedded in the app.

## [0.1.0] - 2026-07-17

### Added

- KEA cross-platform desktop app powered by Tauri, Rust, and React with a three-layer plugin architecture (engines, features, platform).
- Text rewrite feature with built-in modes, custom presets, provider configuration, and global hotkeys.
- Dictation with local Whisper models and OpenAI-compatible remote speech transcription.
- Meeting transcription with screen-capture audio, segmented transcripts, and synthesized notes and titles.
- Text-to-speech with OpenAI TTS integration, local playback, and read-aloud support.
- Light/dark theme system with persistent preferences and per-feature configuration pages.
- History and Logs pages for reviewing past transactions and runtime diagnostics.
- Model management for downloading and switching local Whisper speech models.
- Hotkey binding interface with key-capture recording for global shortcuts.
- KEA-first Makefile, documentation, and release tooling.
- Model download progress events delivered to the UI.

### Changed

- Replaced the retired Python/PyObjC runtime with the KEA Tauri/Rust/React cross-platform stack.
- Moved configuration and credential storage to SQLite and the platform keychain.

### Fixed

- Fixed hotkey rebinding so Cmd modifier assertions work on non-macOS platforms.
- Added Windows icon asset required by Tauri bundling.
- Fixed UI invoke argument keys to use camelCase for Tauri command marshalling.
- Fixed sidebar layout to scroll independently from the main content area.

### Security

## [2.1.1] - 2026-05-29

### Changed

- Resolved the WhisperKit tokenizer from the downloaded model folder instead of a dedicated tokenizer subdirectory.
- Added native pre-commit checks to guard local commits.

### Fixed

- Surfaced rewrite provider HTTP errors so failed rewrites report the underlying status instead of a generic failure.

## [2.1.0] - 2026-05-11

### Added

- Added selection text-to-speech support with provider configuration, credential storage, and settings controls.

### Changed

- Refined speech hotkey handling and notch status feedback so recording and speech state transitions behave more consistently.
- Stabilized the local CI and release packaging workflow.

### Fixed

- Fixed prompt override editing so changes persist while typing.

### Security

## [2.0.2] - 2026-04-21

### Added

### Changed

### Fixed

- Fixed the `Ask Vox` service prompt so Xcode 16.4 no longer rejects its AppKit alert flow for crossing the main actor boundary during release builds.
- Pinned the `FluidAudio` package reference to the verified revision used in local checks so release builds stop drifting with the upstream `main` branch.

### Security

## [2.0.1] - 2026-04-21

### Added

### Changed

### Fixed

- Fixed the native CI and release pipelines so builds and tests run against the supported macOS 15 deployment target instead of requiring macOS 26 runners.

### Security

## [2.0.0] - 2026-04-17

### Added

- Added automatic startup routing to `Settings > Permissions` in the native app on first launch and whenever Accessibility or Microphone access is missing.

### Changed

- Dropped Python and PyObjC support from the repository so VOX now ships, builds, tests, and releases as a Swift-only macOS app.

### Fixed

### Security

## [1.4.10] - 2026-04-14

### Added

- Added a speech provider toggle so dictation can use either local Whisper models or a remote OpenAI-compatible transcription API.
- Added speech-specific remote configuration fields for base URL, API key, and model selection in Preferences.

### Changed

- Defaulted remote speech transcription to `gpt-4o-transcribe` and kept rewrite-provider settings separate from speech-provider settings.

### Fixed

- Fixed remote speech transcription against Codex-LB style backends by routing `backend-api` URLs to the correct `/transcribe` endpoint and handling legacy saved model names.

### Security

## [1.4.9] - 2026-04-09

### Added

### Changed

### Fixed

- Fixed the merged typecheck regression test file so CI linting and test gates pass on `main`.

### Security

## [1.4.8] - 2026-04-09

### Added

- Added macOS text-to-speech output helpers and voice assistant configuration defaults.
- Added wake word detection support with an OpenWakeWord-backed engine abstraction.

### Changed

- Improved popover and recording toast overlays so they follow the active screen and fullscreen spaces more reliably.
- Capped retained log lines in the app log file to keep runtime logs from growing without bound.

### Fixed

- Fixed wake word PCM conversion and model loading so OpenWakeWord integration receives the expected data.
- Fixed text-to-speech result handling so speech synthesis failures can surface correctly.
- Fixed release-blocking mypy regressions in the text-to-speech adapter and logging handler stream management.

### Security

## [1.4.7] - 2026-03-26

### Fixed

- Fixed type mismatch in RecordingToast wave animation where height variable was assigned both int and float values.

## [1.4.6] - 2026-03-25

### Added

- Simplified popover to single scrollable row with post-rewrite state display.

### Changed

- Improved RecordingToast with compact size and wave visualization.

### Fixed

- Fixed popover_on_selection setting not persisting in preferences.

## [1.4.5] - 2026-03-24

### Added

- Added centralized prompts module (`vox/prompts.py`) for all system prompts to improve code organization and maintainability.
- Added `AUDIO_REFINEMENT_PROMPT` constant for speech-to-text cleanup based on OpenWhispr's production-tested prompt.

### Changed

- Refactored system prompts from `vox/api.py` into dedicated `vox/prompts.py` module for better separation of concerns.
- Updated `vox/ui.py` and `vox/preferences.py` to use `get_prompt()` function from prompts module.

### Fixed

- Fixed circular import issue between `vox/api.py` and `vox/prompts.py` by using string literals for dictionary keys instead of enum values.
- Added `RewriteModePromptsDict` wrapper class to support both enum and string key access for backward compatibility in tests.
- Fixed 6 test cases in `tests/test_api.py` that had incorrect prompt retrieval patterns.

## [1.4.4] - 2026-03-24

### Added

- Added `set-version` Makefile target for convenient version updates across all files.

### Changed

### Fixed

### Security

## [1.4.3] - 2026-03-24

### Added

- Added version management documentation to CLAUDE.md.

### Changed

### Fixed

- Fixed variable redefinition error in speech.py that was causing ruff to fail.

### Security

## [1.4.2] - 2026-03-24

### Added

- Added real-time transcription progress indicator with progress bar during speech-to-text processing.

### Changed

- Increased audio level VU meter sensitivity for better microphone feedback (level bar now reaches higher percentages at normal speaking volume).

### Fixed

- Fixed lambda closure issues in progress callbacks that could cause incorrect callback reference capture during transcription.
- Fixed subprocess worker detection to use `sys.executable` instead of `shutil.which("python")` for better frozen app compatibility.
- Fixed recording toast visibility state during speech refinement - toast now properly hides after AI enhancement completes or fails.
- Fixed missing error handling for hotkey text selection failures.

## [1.4.1] - 2026-03-24

### Added

- Added toggle mode for speech-to-text: quick tap of the hotkey keeps recording active, tap again to transcribe.

### Changed

- Clarified speech-to-text documentation to distinguish between toggle mode and hold mode behavior.

### Fixed

- Fixed speech hotkey behavior so quick taps don't prematurely stop recording (proper toggle support).
- Updated tests to reflect new toggle mode behavior for speech hotkeys.

### Security

## [1.4.0] - 2026-03-24

### Added

- Added streaming speech transcription with chunked processing and voice activity detection to improve live dictation handling.
- Added a speech auto-pass threshold preference so auto-formatting can wait for longer transcripts before rewriting.
- Added platform abstraction layers and Linux implementations for preferences, clipboard, notifications, hotkeys, and app shell support.

### Changed

- Improved dictation paste behavior and speech settings handling across the speech flow.
- Switched configuration and secret storage to platform-specific adapters so API credentials and app data use the active OS integration.

### Fixed

- Fixed speech-to-text packaging issues that could break release builds or runtime setup.
- Fixed API key persistence fallback behavior when secure storage is unavailable.

### Security

## [1.3.1] - 2026-03-19

### Added

### Changed

### Fixed

- Fixed the About preferences page so its full content is reachable with the existing preferences scroll view.

### Security

## [1.3.0] - 2026-03-19

### Added

- Added reusable named rewrite presets including Make assertive, Turn into bullet points, Translate to Hindi, and Slack tone.
- Added preset actions to the selection popover so text can be rewritten directly from reusable instructions.
- Added a Speech preference to restore the previous clipboard contents after Vox pastes a transcript or auto-formatted result.
- Added GitHub repository and release links to the About preferences page.

### Changed

- Refactored selection copy and paste handling into a shared pasteboard helper module used by rewrite and speech flows.
- Updated the popover layout to support a richer grid of built-in modes and reusable preset actions.

### Fixed

- Speech transcription and speech auto-formatting now preserve the user’s prior clipboard item after pasting generated text.
- Pasteboard snapshots now clone clipboard items safely, fixing macOS errors when archiving clipboard contents across pasteboards.

## [1.2.1] - 2026-03-19

### Added

- Added background rotating file logging for runtime errors under `~/Library/Application Support/Vox/logs/vox.log`.
- Added an Apache 2.0 `LICENSE` file and project metadata declaring the repository license.
- Added test coverage for the shared logging utilities.

### Changed

- Replaced noisy console debug output with structured application logging across startup, services, hotkeys, selection monitoring, updates, speech, notifications, and config persistence.
- Documented the new runtime log location in the README and development docs to make troubleshooting easier.

### Fixed

- Uncaught main-thread and background-thread exceptions are now captured in the app log, improving diagnosis of service and worker-thread failures.

## [1.2.0] - 2026-03-19

### Added

- Added a new Prompts preferences page so each built-in rewrite mode can use a user-editable system prompt override.
- Added app update support with manual "Check for Updates" actions, a release downloader, and install-on-relaunch flow for packaged Vox app builds.
- Added an automatic update preference that checks for newer GitHub Releases on launch.
- Added test coverage for prompt overrides, update checks, downloads, and installer preconditions.

### Changed

- Reworked rewrite prompt construction to wrap source text in a structured payload so the model treats the selection or transcript as text to transform, not instructions to follow.
- Expanded preset rewrite prompts to be more explicit about preserving meaning and obeying the selected rewrite mode.
- Extended the About preferences page with update controls and moved prompt customization into its own dedicated page.

### Fixed

- Fixed cases where Fix Grammar and other preset rewrites could drift into the domain implied by the input text instead of applying the selected rewrite instruction.
- Fixed prompt overrides so they now apply consistently across services, hotkeys, the popover, and speech auto-formatting.

## [1.1.0] - 2026-03-19

### Added

- Added an optional speech auto-formatting flow that sends transcribed text through a selected rewrite mode before it is pasted.
- Added speech preferences for enabling auto-formatting and choosing which rewrite mode to apply after transcription.
- Added test coverage for speech auto-format configuration and post-transcription behavior.

### Changed

- Updated GitHub Actions workflow dependencies to current Node 24-ready action majors.

### Fixed

- Invalid stored speech auto-format modes now fall back safely to Fix Grammar instead of failing during transcription completion.

## [1.0.0] - 2026-03-19

### Added

- Initial stable release of Vox for macOS.
- Context-menu rewriting in any app with built-in modes for Improve, Fix Grammar, Professional, Concise, Friendly, and custom "Ask Vox..." prompts.
- Global rewrite hotkeys and menu bar preferences for configuring models, shortcuts, launch-at-login, and API connectivity.
- Offline speech-to-text powered by local Whisper models, including downloadable model management, microphone input monitoring, and configurable speech hotkeys.

### Changed

- API keys are stored securely in the macOS Keychain instead of the config file.
- Release packaging now produces signed `.app`, `.zip`, and `.dmg` artifacts suitable for GitHub Releases.

### Fixed

- Migration and persistence edge cases around API key storage and preference updates.
- Hotkey, popover, and text replacement flows for rewrite and speech interactions across supported macOS apps.

## [0.1.4] - 2026-03-19

### Added

- Speech-to-text support powered by local Whisper models.
- "Improve" and "Ask Vox..." rewrite flows.
- Additional preferences coverage for speech, selection monitoring, and UI behavior.

### Changed

- API keys are now stored in the macOS Keychain instead of the config file.
- Hotkey and popover handling were refined for speech and rewrite flows.

### Fixed

- Several migration and persistence edge cases around API key storage.
