!macro NSIS_HOOK_POSTINSTALL
  CreateDirectory "$INSTDIR\bin"
  CopyFiles /SILENT "$INSTDIR\resources\bin\aside.cmd" "$INSTDIR\bin"
  CopyFiles /SILENT "$INSTDIR\resources\bin\aside" "$INSTDIR\bin"
  ExecWait '"$WINDIR\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\resources\user-path.ps1" -Action add -Directory "$INSTDIR\bin"'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  IfFileExists "$INSTDIR\resources\user-path.ps1" 0 +2
    ExecWait '"$WINDIR\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\resources\user-path.ps1" -Action remove -Directory "$INSTDIR\bin"'
!macroend
