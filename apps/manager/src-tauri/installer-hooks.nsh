; Installer hooks — clear the way before the installer writes over the app it is replacing.
;
; MXB App hides to the tray when its window is closed and launches at login, so an
; installer a user started by hand nearly always finds it running; the in-app updater
; launches the installer from inside the app itself. Either way `$INSTDIR\MXB App.exe` — the
; app's own image — can still be held when the copy starts, and NSIS answers that with a
; blunt "error opening file for writing", reported against v0.8.1.
;
; Tauri's own `CheckIfAppIsRunning` is not enough on its own:
;
;   * its prompt's Cancel — and a kill that doesn't take — `Abort` the uninstaller, which
;     makes the installer's `PageLeaveReinstall` bounce back to the "already installed"
;     page. Run it again and you land on the same page: an install loop with no
;     explanation, reported against v0.7.0-beta.1 upgrading from v0.6.3.
;   * it only looks for a live process. A file can be held by something that is no longer
;     one — a process still tearing down, an antivirus reading the image it just watched
;     exit — and then the check finds nothing to close and the copy fails anyway. That is
;     the v0.8.1 report: the "app is running" prompt never appeared, yet the write failed.
;
; So don't rely on winning the race for the lock. Close the app, then clear the path by
; whatever means Windows allows: delete it if we can, and if we can't, *rename* it. An
; image that is mapped can't be deleted or overwritten, but it can be renamed on the same
; volume — that is how browsers replace themselves while running — which leaves the name
; free for `File` no matter who is still holding the old bytes.
;
; PREUNINSTALL matters as much as PREINSTALL: it's the *installed* build's uninstaller
; that the next version's installer runs, and its `Delete` of the main binary is what
; `PageLeaveReinstall` checks before deciding the uninstall failed. Freeing the name there
; is what stops the install loop from recurring.

; `x64.nsh` for `${RunningX64}` and the WOW64 redirection switches `EnsureVc140` needs.
; Guarded internally, so including it here is safe next to whatever the template pulls in.
!include x64.nsh

!macro CloseRunningApp
  ; `/F` because a window that only exists in the tray won't answer a polite close. No
  ; `/T`: the in-app updater launches this installer from inside the app, so the installer
  ; is a child of the process being killed and `/T` would take the installer down with it.
  ; The WebView2 children `/T` used to cover exit with their host anyway, and never hold
  ; the app's own image.
  nsExec::Exec 'taskkill /F /IM "${MAINBINARYNAME}.exe"'
  Pop $0 ; 0 = closed it, 128 = wasn't running. Either is the state we want.
!macroend

; Up to v0.9.2 the app shipped as `frost.exe`. `${MAINBINARYNAME}` no longer names it, so
; everything above walks straight past the build being replaced: an upgrade a user starts by
; hand leaves the old app running in the tray, and its image sits in `$INSTDIR` forever
; because `DropMovedBinaries` only sweeps the current name.
!macro CloseLegacyApp
  nsExec::Exec 'taskkill /F /IM "frost.exe"'
  Pop $0 ; 0 = closed it, 128 = wasn't running. Either is the state we want.
!macroend

!macro DropLegacyBinaries
  Delete "$INSTDIR\frost.exe"
  Delete "$INSTDIR\frost.exe.old*"
  ; NOT `MXB App.exe`: that is the main binary again, and this runs after it is written.
  Delete "$INSTDIR\${LEGACY_PRODUCTNAME}.exe"
  Delete "$INSTDIR\${LEGACY_PRODUCTNAME}.exe.old*"
!macroend

; v0.14.x shipped as `Frost Mod Manager.exe`. Same story as `CloseLegacyApp` above, one
; name later: `${MAINBINARYNAME}` no longer matches it, so `CloseRunningApp` walks straight
; past the build being replaced — and this one is nearly always running, because it parks in
; the tray and launches at login.
!macro CloseRetiredApp
  nsExec::Exec 'taskkill /F /IM "${LEGACY_PRODUCTNAME}.exe"'
  Pop $0 ; 0 = closed it, 128 = wasn't running. Either is the state we want.
!macroend

; The manufacturer key the previous product name was filed under.
;
; MANUFACTURER is emphatically NOT available here, and must not be defined here either. The
; bundler's template includes this file (line 29) *before* it runs its own
; `!define MANUFACTURER` (line 34) — so a `!ifndef MANUFACTURER / !define` guard does fire,
; and then makes the template's own line a fatal `!define: "MANUFACTURER" already defined!`.
; That failed the Windows leg of v0.14.0-beta.1 and beta.2 at `makensis`, after a clean
; fifteen-minute compile, and it can only ever show up in a real release build.
;
; Hence a name of our own for the legacy paths. `${MANUFACTURER}` is still usable *inside* a
; macro below, because a macro body is expanded where it is inserted — which is after the
; template has defined it.
!define LEGACY_MANUFACTURER   "Frost"
!define LEGACY_PRODUCTNAME    "Frost Mod Manager"
!define LEGACY_MANUPRODUCTKEY "Software\${LEGACY_MANUFACTURER}\${LEGACY_PRODUCTNAME}"
!define LEGACY_UNINSTKEY      "Software\Microsoft\Windows\CurrentVersion\Uninstall\${LEGACY_PRODUCTNAME}"

; Retire the install the rename orphaned. v0.14.0 renamed `MXB App` to `Frost Mod Manager`
; and this macro retired `MXB App`; the name is back, so now it retires `Frost Mod Manager`.
;
; Everything the bundler's template uses to find a previous install is keyed on
; ${PRODUCTNAME}, not on the bundle identifier: $INSTDIR's default, both registry keys,
; every shortcut and the login item. Rename the product and the new installer therefore sees
; no previous install at all — its reinstall page aborts, its own old-binary sweep reads an
; empty key, and `%LOCALAPPDATA%\Frost Mod Manager` is left behind with a live exe, its uninstaller,
; its Add/Remove entry and its Run value. Since the app parks in the tray and launches at
; login, the next reboot then starts two of it: two tray icons, two FrostMods, two mod
; watchers. `tauri-plugin-single-instance` cannot help — it dedupes on the identifier, which
; is frozen and therefore the same for both.
;
; Deliberately NOT by running the old uninstaller: its path can reach
; `RmDir /r "$LOCALAPPDATA\${BUNDLEID}"`, and the identifier is frozen — that folder is the
; NEW app's config, its logs and its installed FrostMod.
!macro RetireLegacyInstall
  ReadRegStr $R0 HKCU "${LEGACY_MANUPRODUCTKEY}" ""
  ${If} $R0 != ""
  ${AndIf} $R0 != "$INSTDIR"
  ${AndIf} ${FileExists} "$R0\uninstall.exe"   ; proof it is one of ours, before any RMDir /r
    Delete "$R0\${LEGACY_PRODUCTNAME}.exe"
    Delete "$R0\${LEGACY_PRODUCTNAME}.exe.old*"
    Delete "$R0\uninstall.exe"
    RMDir /r "$R0"
  ${EndIf}

  ; `startMenuFolder` is unset, so the template puts the Start-menu link straight in
  ; $SMPROGRAMS under the product name rather than in a folder of its own.
  Delete "$SMPROGRAMS\${LEGACY_PRODUCTNAME}.lnk"
  Delete "$DESKTOP\${LEGACY_PRODUCTNAME}.lnk"

  ; Add/Remove Programs, the remembered install dir, and the login item. The last one is
  ; what would otherwise leave a second startup entry pointing at a deleted binary.
  DeleteRegKey HKCU "${LEGACY_UNINSTKEY}"
  DeleteRegKey HKCU "${LEGACY_MANUPRODUCTKEY}"
  DeleteRegKey /ifempty HKCU "Software\${MANUFACTURER}"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${LEGACY_PRODUCTNAME}"

  ; The matching `StartupApproved\Run` flag is deliberately LEFT here. It records whether the
  ; player switched the app off in Task Manager, and the new product name carries no flag of
  ; its own yet — so the app reads this one on first launch to carry the choice across, and
  ; clears it then (`delete_legacy_login_item`). Deleting it now would lose the answer before
  ; anything could read it, and the app would switch itself back on.
!macroend

; Put the shortcuts in place once per install.
;
; The in-app updater runs this installer with `/UPDATE`, and the template never creates a
; shortcut in update mode — it expects the old ones to still be there. After the rename they
; aren't: `RetireLegacyInstall` just deleted `Frost Mod Manager.lnk`, so an in-app update
; would leave the app with no Start-menu or desktop entry.
;
; The Start-menu link is written even when one exists: v0.14.x placed an extra `MXB App.lnk`
; there pointing into the Frost Mod Manager folder that was just deleted, and keeping it
; would leave a dead shortcut under the right name.
;
; The flag makes this one-shot, so a shortcut the player deletes stays deleted.
!define SHORTCUTS_FLAG "ShortcutsPlaced"

!macro PlaceShortcuts
  ReadRegDWORD $0 SHCTX "${MANUPRODUCTKEY}" "${SHORTCUTS_FLAG}"
  ${If} $0 <> 1
  ${AndIf} $NoShortcutMode <> 1
    CreateShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\${PRODUCTNAME}.lnk"

    ; A hand-run installer offers the desktop link on its finish page; only an update skips it.
    ${If} $UpdateMode = 1
    ${AndIfNot} ${FileExists} "$DESKTOP\${PRODUCTNAME}.lnk"
      CreateShortcut "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
      !insertmacro SetLnkAppUserModelId "$DESKTOP\${PRODUCTNAME}.lnk"
    ${EndIf}

    WriteRegDWORD SHCTX "${MANUPRODUCTKEY}" "${SHORTCUTS_FLAG}" 1
  ${EndIf}
!macroend

; The template's uninstaller only knows the shortcuts named after the product, so a stray
; old-name link is swept here too. Skipped on
; `/UPDATE`, where the uninstaller runs only to make way for the next build.
!macro RemoveLegacyShortcut
  ${If} $UpdateMode <> 1
    Delete "$SMPROGRAMS\${LEGACY_PRODUCTNAME}.lnk"
    DeleteRegValue SHCTX "${MANUPRODUCTKEY}" "${SHORTCUTS_FLAG}"
  ${EndIf}
!macroend

; Drop the images past installs moved aside. Plain `Delete`, not `/REBOOTOK`: a leftover
; here is an orphan file, not a broken install, and `/REBOOTOK` would raise the reboot flag
; and put a "restart your computer" choice on the finish page over it.
!macro DropMovedBinaries
  Delete "$INSTDIR\${MAINBINARYNAME}.exe.old*"
!macroend

; Leave `$INSTDIR\${MAINBINARYNAME}.exe` free for the installer to write.
!macro FreeMainBinary
  !insertmacro DropMovedBinaries

  ; A process that was just killed can hold its image for a moment longer, so give the
  ; delete a few tries before concluding someone means to keep it. Two seconds all told,
  ; and only when it's actually held — the first pass carries the normal case.
  StrCpy $1 8
  ${Do}
    ${IfNot} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
      ${ExitDo}
    ${EndIf}

    Delete "$INSTDIR\${MAINBINARYNAME}.exe"
    ${IfNot} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
      ${ExitDo}
    ${EndIf}

    IntOp $1 $1 - 1
    ${If} $1 <= 0
      ${ExitDo}
    ${EndIf}
    Sleep 250
  ${Loop}

  ; Still there. Move it out of the name instead of fighting for it. The numbered suffix
  ; covers the one case a plain `.old` can't: a past install already parked a still-running
  ; app there and it has not been restarted since, so `DropMovedBinaries` couldn't clear
  ; it. Normally nothing is parked and this stops at `.old0`.
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $2 0
    ${Do}
      StrCpy $3 "$INSTDIR\${MAINBINARYNAME}.exe.old$2"
      ${IfNot} ${FileExists} "$3"
        ${ExitDo}
      ${EndIf}
      IntOp $2 $2 + 1
    ${LoopUntil} $2 >= 10
    Delete "$3" ; only reachable with every slot taken; best effort, then take the name.
    Rename "$INSTDIR\${MAINBINARYNAME}.exe" "$3"
  ${EndIf}
!macroend

; The Visual C++ 2015-2022 x64 runtime, which the app cannot start without.
;
; `MXB App.exe` imports exactly two symbols from `MSVCP140.dll` — `std::_Xout_of_range` and
; `std::_Xlength_error`, the STL's throw helpers — by way of UnRAR's C++ sources, which
; `unrar_sys` builds against the dynamic CRT. `MSVCP140.dll` is not an inbox Windows file;
; it arrives only with the redistributable. On a machine that has never had it the first
; launch dies in the loader with
;
;   The application was unable to start correctly (0xc000007b)
;
; and nothing else — no window, no log line, nothing the app can report, because this
; happens before `main`. Every build since v0.3.2 has carried the import; it stays invisible
; because some other game nearly always brings the runtime in first. What exposes it is a
; clean Windows: reported by a player who had been running the app for weeks and hit this
; the day after resetting their PC.
;
; `crate::vcruntime` already detects and installs this exact package and cannot help here —
; it runs inside the process that can't start. The installer is the last thing that runs
; before the dependency matters, so the check belongs here.

!define VC140_URL "https://aka.ms/vs/17/release/vc_redist.x64.exe"

; Sets `$0` to 1 when the runtime is present, 0 when any part of it is missing.
;
; The same three files `VC140_DLLS` probes, not just the one we import: FrostMod needs the
; other two, one package carries all three, and this is the one moment we are already
; fetching it. `vcruntime140_1.dll` is the one that catches a machine still on the original
; 2015 package.
!macro ProbeVc140
  ; NSIS builds 32-bit installers, so under WOW64 every `$SYSDIR` read is redirected to
  ; `SysWOW64` — the *32-bit* runtime's home, and the wrong question. Left alone, this
  ; probe would report the x64 runtime missing on a machine that has it and present on a
  ; machine that only has the x86 package. Unredirected, `$SYSDIR` means what it says.
  ${DisableX64FSRedirection}
  StrCpy $0 1
  ${IfNot} ${FileExists} "$SYSDIR\vcruntime140.dll"
    StrCpy $0 0
  ${ElseIfNot} ${FileExists} "$SYSDIR\vcruntime140_1.dll"
    StrCpy $0 0
  ${ElseIfNot} ${FileExists} "$SYSDIR\msvcp140.dll"
    StrCpy $0 0
  ${EndIf}
  ${EnableX64FSRedirection}
!macroend

; Inserted once, from `NSIS_HOOK_PREINSTALL`. The label below makes a second insertion a
; compile error rather than a quiet duplicate-symbol surprise.
!macro EnsureVc140
  ; A 32-bit Windows can't run this app at all, so there is nothing to preflight there.
  ${If} ${RunningX64}
    !insertmacro ProbeVc140
    ${If} $0 == 0
      DetailPrint "Installing the Microsoft Visual C++ 2015-2022 (x64) runtime..."

      ; `NSISdl`, the downloader the template carries, speaks plain HTTP; this URL is HTTPS
      ; and redirects. PowerShell is inbox on every Windows the app supports. `$\'` is a
      ; literal quote — the command below reaches PowerShell as ordinary single-quoted
      ; arguments.
      ;
      ; `-TimeoutSec` because an install that hangs on a dead connection is worse than one
      ; that fails: the failure has a message box behind it and a user who can act on it.
      nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -Command "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -UseBasicParsing -TimeoutSec 120 -Uri $\'${VC140_URL}$\' -OutFile $\'$PLUGINSDIR\vc_redist.x64.exe$\'"'
      Pop $1

      ${If} ${FileExists} "$PLUGINSDIR\vc_redist.x64.exe"
        ; Burn bundle switches, which are not the 2008 package's — it treats a bare `/q` as
        ; unknown and does nothing.
        nsExec::ExecToLog '"$PLUGINSDIR\vc_redist.x64.exe" /install /quiet /norestart'
        Pop $1
      ${EndIf}

      ; Re-probe rather than read an exit code. A captive portal answers 200 with an HTML
      ; page that is not an installer, and the package itself exits 1638 when a newer build
      ; is already in — neither number means what it looks like. The files either exist now
      ; or they don't.
      !insertmacro ProbeVc140
      ${If} $0 == 0
        ; Never `Abort`. A half-installed folder helps nobody, and someone who fetches the
        ; runtime by hand afterwards should find the app already waiting for it.
        ;
        ; Silent is the in-app updater running this installer from inside the app. A modal
        ; there would hang an update with no window to answer it.
        ${IfNot} ${Silent}
          MessageBox MB_YESNO|MB_ICONEXCLAMATION "MXB App needs the Microsoft Visual C++ 2015-2022 (x64) runtime, and this PC doesn't have it. Installing it just now didn't work.$\r$\n$\r$\nMXB App is installed either way, but it will close on launch with error 0xc000007b until the runtime is in. Open Microsoft's download page?" IDNO vc140_declined
          ExecShell "open" "${VC140_URL}"
          vc140_declined:
        ${EndIf}
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro CloseRunningApp
  !insertmacro CloseLegacyApp
  ; Before RetireLegacyInstall: its folder cannot be deleted while its image is running.
  !insertmacro CloseRetiredApp
  !insertmacro RetireLegacyInstall
  !insertmacro FreeMainBinary
  ; Last: freeing the binary is a race against a process that just died, while this can
  ; spend a minute on the wire.
  !insertmacro EnsureVc140
!macroend

; By now anything we moved aside is dead, so this is the pass that usually clears it and
; leaves the install folder with nothing but the build that was just written.
!macro NSIS_HOOK_POSTINSTALL
  !insertmacro DropMovedBinaries
  !insertmacro DropLegacyBinaries
  !insertmacro PlaceShortcuts
!macroend

; The uninstaller's own `RMDir "$INSTDIR"` runs before its POSTUNINSTALL hook, so the
; leftovers have to go here for the folder to come out with them.
; Take MXB App's own plugins back out of the game before the binary that knows where they are
; goes. Left in, the game kept loading FrostMod after an uninstall: presets and the default gear
; it puts on the rider still applied with the app gone. The binary finds every game folder the
; app used (saved setting, FrostMod's records, the manifest, Steam) and removes only our files;
; see `game_cleanup.rs`. It always exits 0, and the manifest pass below still runs after it, for
; a binary that can't start (no VC++ runtime).
!macro CleanupGame
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    DetailPrint "Removing MXB App's plugins from the game..."
    nsExec::ExecToLog '"$INSTDIR\${MAINBINARYNAME}.exe" --cleanup-game'
    Pop $0
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro CloseRunningApp
  !insertmacro CloseLegacyApp
  !insertmacro CloseRetiredApp
  ; After the app is closed (it rewrites the plugin while it runs), before its binary is freed.
  !insertmacro CleanupGame
  !insertmacro FreeMainBinary
  !insertmacro DropLegacyBinaries
  !insertmacro RemoveLegacyShortcut
  ; Game plugins live outside $INSTDIR. Rust records only directories it actually installed
  ; into; on a real uninstall, remove only our fixed filenames from those directories. Never
  ; run this during /UPDATE, whose uninstaller is only clearing the way for the next build.
  ${If} $UpdateMode <> 1
    IfFileExists "$INSTDIR\installed-plugin-dirs.txt" 0 plugins_done
    FileOpen $0 "$INSTDIR\installed-plugin-dirs.txt" r
    plugins_next:
      ClearErrors
      FileRead $0 $1
      IfErrors plugins_close
      ; Rust writes CRLF after every path, so strip exactly those two characters.
      StrCpy $1 $1 -2
      StrCmp $1 "" plugins_next
      Delete "$1\frostmod.dlo"
      Delete "$1\frostmod_session.dlo"
      Delete "$1\frostmod.dir"
      RMDir /r "$1\frostmod_data"
      Delete "$1\mxbsecure.dlo"
      Delete "$1\mxbsecure.dir"
      Goto plugins_next
    plugins_close:
      FileClose $0
      Delete "$INSTDIR\installed-plugin-dirs.txt"
    plugins_done:
  ${EndIf}
!macroend
