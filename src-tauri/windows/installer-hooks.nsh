; Oriole replaces Messaging (the app's name before v0.4.0). A new product
; name means a new install folder and a new Apps & features entry, so the
; installer offers to remove Messaging rather than leave both installed.
;
; Messaging's uninstaller runs silently WITHOUT /DELETEAPPDATA. In Tauri's
; template (tauri-cli 2.13.0, which built Messaging 0.3.3) that switch is the
; only thing that deletes %APPDATA%\app.desktop-messaging and
; %LOCALAPPDATA%\app.desktop-messaging, so every sign-in stays for Oriole to
; move on its first launch (src-tauri/src/migrate.rs).

!define ORIOLE_LEGACY_UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Messaging"
!define ORIOLE_RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

!macro NSIS_HOOK_PREINSTALL
  Push $R0
  Push $R1
  Push $R2
  Push $R3

  ReadRegStr $R0 HKCU "${ORIOLE_LEGACY_UNINSTKEY}" "UninstallString"
  ReadRegStr $R1 HKCU "${ORIOLE_LEGACY_UNINSTKEY}" "InstallLocation"

  ; Tauri stores InstallLocation in quotes; `_?=` needs the bare path.
  StrCpy $R3 $R1 1
  ${If} $R3 == '"'
    StrCpy $R1 $R1 "" 1
    StrCpy $R1 $R1 -1
  ${EndIf}

  ${If} $R0 != ""
  ${AndIf} $R1 != ""
  ${AndIf} ${FileExists} "$R1\uninstall.exe"
    ${If} ${Silent}
      Goto oriole_remove_messaging
    ${EndIf}
    MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON1 "Oriole replaces Messaging. Remove Messaging now?$\n$\nYour sign-ins and settings move to Oriole the first time it opens. If Messaging is open, it will be closed." IDYES oriole_remove_messaging
    Goto oriole_messaging_done

    oriole_remove_messaging:
      ; Messaging's uninstaller deletes its "start at sign-in" entry. Keep it,
      ; so Oriole can carry the choice over on first launch and then remove it.
      ReadRegStr $R2 HKCU "${ORIOLE_RUN_KEY}" "Messaging"
      ; `_?=` runs the uninstaller in place, so ExecWait waits for it.
      ExecWait '"$R1\uninstall.exe" /S _?=$R1'
      ${If} $R2 != ""
        WriteRegStr HKCU "${ORIOLE_RUN_KEY}" "Messaging" $R2
      ${EndIf}
      ; Run in place, the uninstaller can't delete itself.
      Delete "$R1\uninstall.exe"
      RMDir "$R1"

    oriole_messaging_done:
  ${EndIf}

  Pop $R3
  Pop $R2
  Pop $R1
  Pop $R0
!macroend
