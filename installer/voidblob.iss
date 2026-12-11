[Tasks]
Name: "autostart"; Description: "{cm:AutoStartProgram,VoidBlob}"; GroupDescription: "{cm:AutoStartProgramGroupDescription}"

[Registry]
; Lancement à l'ouverture de session (utilisateur courant). Retiré à la désinstallation.
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "VoidBlob"; ValueData: """{app}\VoidBlob.exe"""; Flags: uninsdeletevalue; Tasks: autostart
