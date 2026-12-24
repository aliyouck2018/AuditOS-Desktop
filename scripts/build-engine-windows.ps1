# Run from any directory; Python 3.12 x64 is a build-only prerequisite.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    python -c "import sys, struct; assert sys.version_info[:2] == (3,12) and struct.calcsize('P') == 8"
    if ($LASTEXITCODE -ne 0) { throw "Python 3.12 x64 requis" }
    python -m venv .venv
    if ($LASTEXITCODE -ne 0) { throw "Creation venv failed" }
    $python = Join-Path $root ".venv/Scripts/python.exe"
    & $python -m pip install -r python/engine/requirements-build.txt
    if ($LASTEXITCODE -ne 0) { throw "Installation PyInstaller failed" }
    & $python -c "import polars, reportlab, docx, pypdfium2"
    if ($LASTEXITCODE -ne 0) { throw "Engine dependencies missing" }
    & $python -m unittest discover -s tests -p test_m45_engine.py
    if ($LASTEXITCODE -ne 0) { throw "Engine protocol tests failed" }
    # PyInstaller interprets --add-data relative to the generated spec.
    # Resolve source and search path before writing the spec in target/engine.
    $engineSource = Join-Path $root "python/engine"
    $fonts = Join-Path $engineSource "fonts"
    $entryPoint = Join-Path $engineSource "main.py"
    & $python -m PyInstaller --clean --noconfirm --onefile --collect-all reportlab --collect-all docx --collect-all pypdfium2 --collect-all pypdfium2_raw --collect-all polars --paths "$engineSource" --hidden-import reporting --hidden-import analytics --add-data "$fonts;fonts" --name auditos-engine --distpath target/engine/dist --workpath target/engine/build --specpath target/engine "$entryPoint"
    if ($LASTEXITCODE -ne 0) { throw "Engine packaging failed" }
    $dir = Join-Path $root "apps/desktop/src-tauri/binaries"
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    $engine = Join-Path $dir "auditos-engine-x86_64-pc-windows-msvc.exe"
    Copy-Item target/engine/dist/auditos-engine.exe $engine -Force
    & $python scripts/smoke-engine.py $engine
    if ($LASTEXITCODE -ne 0) { throw "Packaged engine smoke failed" }
    Get-Item $engine | Select-Object Name,Length
    Get-FileHash $engine -Algorithm SHA256
} finally {
    Pop-Location
}
