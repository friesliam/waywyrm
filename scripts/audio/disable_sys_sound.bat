@echo off

reg add "HKCU\AppEvents\Schemes" /ve /t REG_SZ /d ".None" /f
RUNDLL32.EXE user32.dll,UpdatePerUserSystemParameters

exit
