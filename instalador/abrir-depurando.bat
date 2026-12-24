@echo off
rem Abre ResearchCouncil con el puerto de depuracion local de WebView2 (127.0.0.1:9222) para inspeccionar los paneles.
rem Mientras esta abierta asi, cualquier programa del equipo puede leer las sesiones: cerrarla al terminar.
rem El instalador lo deja junto a ResearchCouncil.exe; desde el repo, busca la app instalada.
tasklist /fi "imagename eq ResearchCouncil.exe" | find /i "ResearchCouncil.exe" >nul && (echo ResearchCouncil ya esta abierta. Cierrala y vuelve a abrir este archivo. & pause & exit /b)
set "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-background-timer-throttling --remote-debugging-port=9222"
set "APP=%~dp0ResearchCouncil.exe"
if not exist "%APP%" set "APP=%LOCALAPPDATA%\Programs\ResearchCouncil\ResearchCouncil.exe"
start "" "%APP%"
