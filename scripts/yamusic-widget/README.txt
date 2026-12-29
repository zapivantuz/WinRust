YaMusic RS Plus - WinRust v0.9.1 widget (Windows x64)
Based on View Bar Spotify by jefimdev (WinRust MIT / Apache-2.0).

1. Install/update original WinRust v0.9.1, including its taskbar and View Bar Spotify.
   Keep the working v0.9.0 archive as a fallback. Do not mix the two versions.
2. Extract this entire ZIP.
3. Right-click Install-Topbar.cmd, Run as administrator, verify that v0.9.1 is
   installed and type YES. The script stages and verifies the copy and keeps the
   original v0.9.1 executable. It does NOT stop the taskbar or change registry,
   permissions, scheduled tasks or security settings. Restart Windows.
4. After restarting, run Install-Widget.cmd as your normal user. Confirm YES.
   This replaces the existing widget and restarts it. Its versioned original
   backup is stored separately from v0.9.0.
5. Keep using the existing volume-enabled YaMusic RS Plus build with "Управление
   из WinRust" enabled. No new YaMusic update is needed for this WinRust port.

The volume button sits immediately after Next. Hover for the vertical slider,
click to mute/restore, or use the wheel (5% per notch). Other controls and
Discord integration in YaMusic continue to use the same local protocol.
The reserved primary horizontal slot is 232 DIP; vertical/side bars are not
supported. No additional background service. Cover art is from SMTC.
The original WinRust v0.9.1 features and settings are retained in the source;
actual Windows themes, DPI, fullscreen and installation need a live PC test.

Rollback: Restore-Original.cmd restores the original v0.9.1 widget.
Restore-Topbar.cmd (administrator), followed by a reboot, restores the backed-up
original v0.9.1 topbar. Restore-Previous.cmd undoes the last widget swap.
If a WinRust update overwrites the two binaries, do not mix old and new builds.
The binaries are unsigned; keep the backups and do not disable Defender.
