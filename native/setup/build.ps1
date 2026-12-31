# Run after cargo build --release, or use -PreviewOnly before building. Windows ships the compiler
# alongside the .NET Framework used by the offline wizard.
[CmdletBinding(DefaultParameterSetName='Package')]
param(
  [Parameter(Mandatory,ParameterSetName='Package')][string]$Iscc,
  [Parameter(Mandatory,ParameterSetName='Preview')][switch]$PreviewOnly
)
Set-Location (Split-Path -Parent $PSScriptRoot)
$ErrorActionPreference = 'Stop'
$framework = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319'
$csc = Join-Path $framework 'csc.exe'
$version = (cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
if ($version -notmatch '^2\.\d+\.\d+(-beta\.\d+)?$') { throw 'Unexpected version' }
if (!(Select-String -Path setup.iss -SimpleMatch "AppVersion=$version")) { throw 'Mismatched setup.iss version' }
New-Item -ItemType Directory -Force target/wizard,out | Out-Null
$numericVersion = ($version -split '-')[0] + '.0'
@"
[assembly: System.Reflection.AssemblyVersion("$numericVersion")]
[assembly: System.Reflection.AssemblyFileVersion("$numericVersion")]
[assembly: System.Reflection.AssemblyInformationalVersion("$version")]
namespace KimiSetup { static class Build { public const string Label = "v$version"; } }
"@ | Set-Content -Encoding ascii target\wizard\Version.cs
# Compile the shared WPF view once instead of parsing loose XAML at every launch.
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$msbuild = Join-Path $framework 'MSBuild.exe'
if (Test-Path $vswhere) {
    $vsbuild = & $vswhere -latest -products '*' -requires Microsoft.Component.MSBuild -find 'MSBuild\**\Bin\MSBuild.exe' | Select-Object -First 1
    if ($vsbuild) { $msbuild = $vsbuild }
}
& $msbuild setup\WizardView.csproj /nologo /verbosity:minimal /target:Rebuild
if ($LASTEXITCODE) { throw 'Unable to compile the wizard view' }
$view = 'target\wizard\view\obj\WizardView.g.resources'
if (!(Test-Path $view)) { throw 'Missing compiled wizard view' }
$common = @(
  '/nologo','/platform:x64','/optimize+','/codepage:65001',
  '/win32icon:assets\kimi-terminal.ico','/win32manifest:assets\kimi-terminal.exe.manifest',
  '/r:System.dll','/r:System.Core.dll','/r:System.Drawing.dll','/r:System.Windows.Forms.dll',
  '/r:System.Xaml.dll','/r:System.Xml.dll',
  "/r:$framework\WPF\WindowsBase.dll","/r:$framework\WPF\PresentationCore.dll",
  "/r:$framework\WPF\PresentationFramework.dll",
  '/resource:assets\surprise.jpg,surprise.jpg'
)
$clips = @('/resource:setup\media\dragon.jpg,dragon.jpg','/resource:setup\media\3.kma,3.kma','/resource:setup\media\6.kma,6.kma','/resource:setup\media\4.kma,4.kma','/resource:setup\media\5.gif,5.gif')
$keepClip = '/resource:setup\media\66.kma,66.kma'
# Framework csc treats forward slashes as option prefixes, even inside paths.
& $csc @common /target:exe "/resource:$view,Preview.g.resources" /main:KimiSetup.PreviewTest /out:target\wizard\Preview.exe @clips $keepClip setup\FirstPaint.cs setup\Wizard.cs setup\Preview.cs target\wizard\Version.cs
if ($LASTEXITCODE) { throw 'Wizard preview failed to compile' }
& .\target\wizard\Preview.exe
if ($LASTEXITCODE) { throw 'Wizard rendering or animation playback failed' }
if ($PreviewOnly) { return }
& $csc @common /target:winexe /define:MAINTENANCE "/resource:$view,Farewell.g.resources" /out:target\wizard\Farewell.exe $keepClip setup\FirstPaint.cs setup\Wizard.cs target\wizard\Version.cs
if ($LASTEXITCODE) { throw 'Maintenance UI failed to compile' }
& $Iscc "/DNumericVersion=$numericVersion" setup.iss
if ($LASTEXITCODE) { throw 'Installer engine failed to compile' }
$installer = "out\Kimi-Terminal-$version-Windows-x64-Setup.exe"
& $csc @common /target:winexe "/out:$installer" "/resource:$view,Kimi-Terminal-$version-Windows-x64-Setup.g.resources" @clips '/resource:target\wizard\Engine.exe,Engine.exe' setup\FirstPaint.cs setup\Wizard.cs target\wizard\Version.cs
if ($LASTEXITCODE) { throw 'Installer UI failed to compile' }
