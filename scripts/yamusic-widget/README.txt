YaMusic RS Plus — WinRust v0.9.0 widget (Windows x64)
Based on View Bar Spotify by jefimdev (WinRust MIT / Apache-2.0).

1. Install / enable View Bar Spotify in original WinRust v0.9.0.
2. Update YaMusic RS Plus to the companion build with "Управление из WinRust" enabled.
3. Extract the entire ZIP; run Install-Widget.cmd as your normal user.
   It backs up the old view-bar-spotify.exe and replaces only that executable.
   The widget installer does not change topbar or Windows settings.
   For floating / rounded / compact themes the companion topbar.exe is required.
   It must replace the installed v0.9.0 topbar at %ProgramFiles%\topbar\topbar.exe
   after backing up the original and stopping the running topbar. Administrator
   access is required. Restart using the existing WinRust startup mechanism.
   Restore the original topbar.exe in the same manner if needed. Do not mix
   this binary with other WinRust versions. Do not disable Defender.
4. To restore the original, run Restore-Original.cmd. To undo the latest replacement,
   run Restore-Previous.cmd. Both leave the topbar untouched.
5. For existing working YaMusic/WinRust integrations, this volume-only update needs
   only the new YaMusic RS Plus client and Install-Widget.cmd from this archive.
   DO NOT replace topbar.exe again; the slot protocol and 232 px width are unchanged.
   Hover the speaker after Next for the vertical slider, click to mute/restore,
   or use the wheel (5% per notch). If the new client is not yet running or opt-in
   is disabled, the speaker is dimmed. Volume only affects YaMusic. An update of WinRust may overwrite the widget.

The replacement uses the existing widget's in-bar layered surface and native reserved space (with the companion topbar),
not a floating mini-player above the bar. At 100% DPI the maximum width is 232 px.
If space runs out it hides text first, then controls. On a short dock without the companion topbar, it hides rather than floating above the bar. It only displays YaMusic RS Plus.
Standard transport controls are via SMTC; extra actions require explicit local
permission in YaMusic. Cover art is from SMTC. No separate 3D process or hover card,
no audio fetching by this widget. UI refresh is limited to about two times per second
while visible. The stock widget's startup entry remains, now opening the replacement.

The app has no digital signature; keep the original backup. Windows runtime and
different display scaling still need to be tested on the user's actual PC.
