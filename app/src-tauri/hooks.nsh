; Tanpa ini, browser tetap mencari penghubung yang sudah dicopot. Stowy mendaftarkannya lagi saat dimulai.
!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegKey HKCU "Software\Google\Chrome\NativeMessagingHosts\dev.stowy.chrome"
  DeleteRegKey HKCU "Software\Chromium\NativeMessagingHosts\dev.stowy.chrome"
  Delete "$LOCALAPPDATA\Stowy\chrome-host.json"
!macroend
