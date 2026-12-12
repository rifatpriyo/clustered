; oriole replaces Messaging (the app's name before v0.4.0). A new product
; name means a new install folder and a new Apps & features entry, so the
; installer offers to remove Messaging rather than leave both installed.
;
; Messaging's uninstaller runs silently WITHOUT /DELETEAPPDATA. In Tauri's
; template (tauri-cli 2.13.0, which built Messaging 0.3.3) that switch is the
; only thing that deletes %APPDATA%\app.desktop-messaging and
; %LOCALAPPDATA%\app.desktop-messaging, so every sign-in stays for oriole to
; move on its first launch (src-tauri/src/migrate.rs).

!define ORIOLE_LEGACY_UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Messaging"
!define ORIOLE_RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

; Before v0.5.0 the name had a capital O. Windows keeps an existing file's case
; when it is overwritten, so a shortcut named Oriole.lnk would stay that way.
; It is renamed, not deleted: during an in-app update (/UPDATE) Tauri's template
; doesn't create shortcuts again, so a deleted one would be gone for good.
!macro ORIOLE_LOWERCASE_SHORTCUT FOLDER
  FindFirst $R0 $R1 "${FOLDER}\Oriole.lnk"
  FindClose $R0
  ; S== compares case, so this runs only once.
  ${If} $R1 S== "Oriole.lnk"
    Rename "${FOLDER}\Oriole.lnk" "${FOLDER}\oriole-renaming.lnk"
    Rename "${FOLDER}\oriole-renaming.lnk" "${FOLDER}\oriole.lnk"
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  Push $R0
  Push $R1
  Push $R2
  Push $R3

  !insertmacro ORIOLE_LOWERCASE_SHORTCUT "$SMPROGRAMS"
  !insertmacro ORIOLE_LOWERCASE_SHORTCUT "$DESKTOP"

  ReadRegStr $R0 HKCU "${ORIOLE_LEGACY_UNINSTKEY}" "UninstallString"
  ReadRegStr $R1 HKCU "${ORIOLE_LEGACY_UNINSTKEY}" "InstallLocation"

  ; Tauri stores InstallLocation in quotes; `_?=` needs the bare path.
  StrCpy $R3 $R1 1
  ${If} $R3 == '"'
    StrCpy $R1 $R1 "" 1
    StrCpy $R1 $R1 -1
  ${EndIf}

  ; An in-app update runs without questions, and the first install already asked.
  ${If} $UpdateMode <> 1
  ${AndIf} $R0 != ""
  ${AndIf} $R1 != ""
  ${AndIf} ${FileExists} "$R1\uninstall.exe"
    ${If} ${Silent}
      Goto oriole_remove_messaging
    ${EndIf}
    MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON1 "oriole replaces Messaging. Remove Messaging now?$\n$\nYour sign-ins and settings move to oriole the first time it opens. If Messaging is open, it will be closed." IDYES oriole_remove_messaging
    Goto oriole_messaging_done

    oriole_remove_messaging:
      ; Messaging's uninstaller deletes its "start at sign-in" entry. Keep it,
      ; so oriole can carry the choice over on first launch and then remove it.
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
