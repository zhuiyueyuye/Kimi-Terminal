#requires -Version 5.1
# Run on an isolated Windows desktop, after the silent install test has uninstalled.
param(
    [Parameter(Mandatory)][string] $Setup,
    [Parameter(Mandatory)][string] $Dir,
    [string] $Screens
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationTypes, UIAutomationClient
Add-Type -Namespace KimiTest -Name WindowStyle -MemberDefinition @'
    [System.Runtime.InteropServices.DllImport("user32.dll", EntryPoint="GetWindowLongW")]
    public static extern int GetWindowLong(System.IntPtr handle, int index);
    [System.Runtime.InteropServices.DllImport("user32.dll", CharSet=System.Runtime.InteropServices.CharSet.Unicode)]
    public static extern System.IntPtr FindWindow(string type, string caption);
    public static System.IntPtr ByTitle(string title) { return FindWindow(null, title); }
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    public static extern bool IsWindowVisible(System.IntPtr handle);
'@
$Dir = [IO.Path]::GetFullPath($Dir).TrimEnd('\')
$registration = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\KimiTerminalNativeBeta_is1'
$exe = Join-Path $Dir 'Kimi Terminal.exe'
$shortcut = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'Kimi Terminal.lnk'
$marker = Join-Path $Dir 'config\keep-me.txt'
if ((Test-Path $registration) -or (Test-Path -LiteralPath $shortcut) -or
    ((Test-Path -LiteralPath $Dir) -and (Get-ChildItem -LiteralPath $Dir -Force))) {
    throw 'The UI test requires a clean install directory and no existing Kimi Terminal installation.'
}

function New-IdCondition([string] $Id) {
    [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $Id)
}

# Time the user-visible response and the interactive window independently.
function Start-WizardMeasured([string] $File, [string] $Options, [string] $Title) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $process = Start-Process -FilePath $File -ArgumentList $Options -PassThru
    $paint = $null
    do {
        if ($null -eq $paint) {
            $cover = [KimiTest.WindowStyle]::FindWindow('Static', 'KimiFirstPaint')
            if ($cover -ne [IntPtr]::Zero -and [KimiTest.WindowStyle]::IsWindowVisible($cover)) {
                $paint = $timer.ElapsedMilliseconds
            }
        }
        $wnd = [KimiTest.WindowStyle]::ByTitle($Title)
        if ($wnd -ne [IntPtr]::Zero -and [KimiTest.WindowStyle]::IsWindowVisible($wnd)) {
            $shown = $timer.ElapsedMilliseconds
            if ($null -eq $paint) { $paint = $shown }
            Write-Host "$Title first visible: $paint ms, wizard visible: $shown ms"
            $script:launchWatch = $timer
            return $process
        }
        Start-Sleep -Milliseconds 12
    } while ($timer.Elapsed.TotalSeconds -lt 30)
    throw "No visible wizard for $Title"
}

function Assert-ContinuousProgress {
    $scope = [System.Windows.Automation.TreeScope]::Descendants
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        if (![KimiTest.WindowStyle]::IsWindowVisible($script:removeHandle)) { throw 'Wizard disappeared during removal' }
        $window = [System.Windows.Automation.AutomationElement]::FromHandle($script:removeHandle)
        $bar = $window.FindFirst($scope, (New-IdCondition 'WizardProgress'))
        if ($bar -and !$bar.Current.IsOffscreen) {
            Write-Host "Visible removal progress on original window $script:removeHandle"
            return
        }
        Start-Sleep -Milliseconds 20
    } while ($timer.Elapsed.TotalSeconds -lt 4)
    throw 'Removal never showed a progress bar'
}

# Resolve each action from the desktop. Never click by screen coordinates.
function Invoke-WizardButton([string] $Id, [string] $Label, [string] $Title = '') {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $windowId = New-IdCondition 'KimiWizard'
    $buttonId = New-IdCondition $Id
    $headingId = New-IdCondition 'Heading'
    $scope = [System.Windows.Automation.TreeScope]::Descendants
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $last = 'no matching window'
    do {
        $windows = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $windowId)
        foreach ($window in $windows) {
            try {
                $heading = $window.FindFirst($scope, $headingId)
                $button = $window.FindFirst($scope, $buttonId)
                $last = "pid=$($window.Current.ProcessId), heading=$($heading.Current.Name), button=$($button.Current.Name)"
                if (!$button -or !$button.Current.IsEnabled -or $button.Current.IsOffscreen) { continue }
                if (($button.Current.Name -replace '\s', '') -cne $Label) { continue }
                if ($Title -and (($heading.Current.Name -replace '\s', '') -cne ($Title -replace '\s', ''))) { continue }
                $pattern = $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
            } catch [System.Windows.Automation.ElementNotAvailableException] {
                continue
            }
            if ($Id -in 'Remove','Keep') {
                Write-Host "Uninstall choices ready: $($script:launchWatch.ElapsedMilliseconds) ms"
                $script:removeHandle = [IntPtr]$window.Current.NativeWindowHandle
                $script:removePID = $window.Current.ProcessId
            }
            if ($Title -in '伤心，本耄不想再看到你了','还敢继续直面本耄？算你识相！') {
                $handle = [IntPtr]$window.Current.NativeWindowHandle
                if ($script:removeHandle -ne $handle -or $script:removePID -ne $window.Current.ProcessId) {
                    throw 'Removal result appeared in a different window'
                }
                if (([KimiTest.WindowStyle]::GetWindowLong($handle, -20) -band 8) -ne 0) {
                    throw 'Removal result should not pin itself above other apps'
                }
                Write-Host "Verified continuous, non-topmost removal window $handle"
            }
            Write-Host "UI $Id ($last)"
            $pattern.Invoke()
            return
        }
        Start-Sleep -Milliseconds 150
    } while ($clock.Elapsed.TotalSeconds -lt 45)
    throw "Expected $Id '$Label' on '$Title' within 45 seconds. Last UI state: $last"
}

function Accept-Agreement {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $scope = [System.Windows.Automation.TreeScope]::Descendants
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        $window = $root.FindFirst([System.Windows.Automation.TreeScope]::Children, (New-IdCondition 'KimiWizard'))
        if ($window) {
            $check = $window.FindFirst($scope, (New-IdCondition 'AcceptTerms'))
            $next = $window.FindFirst($scope, (New-IdCondition 'TermsNext'))
            if ($check -and $next -and !$check.Current.IsOffscreen) {
                Write-Host "Terms control ready: $($script:launchWatch.ElapsedMilliseconds) ms"
                $toggle = $check.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
                if ($next.Current.IsEnabled -or $toggle.Current.ToggleState -ne [System.Windows.Automation.ToggleState]::Off) {
                    throw 'Agreement was pre-accepted or could be skipped'
                }
                $toggle.Toggle()
                Invoke-WizardButton TermsNext '下一步' '先和本耄约法三章'
                return
            }
        }
        Start-Sleep -Milliseconds 150
    } while ($clock.Elapsed.TotalSeconds -lt 30)
    throw 'Agreement checkbox missing'
}

function Start-TestInstall {
    Start-WizardMeasured $Setup ('/DIR="{0}"' -f $Dir) '安装 Kimi Terminal'
}

function Start-TestUninstall {
    $command = (Get-ItemProperty -LiteralPath $registration).UninstallString
    if ($command -notmatch '^\s*"?(?<file>.+?\\unins\d+\.exe)"?\s+(?<options>.+)$') {
        throw "Unexpected uninstall command: $command"
    }
    $file = [IO.Path]::GetFullPath($Matches.file)
    $options = $Matches.options
    if (!$file.StartsWith("$Dir\", [StringComparison]::OrdinalIgnoreCase) -or
        $options -notmatch '(?:^|\s)/KIMIUI(?:\s|$)' -or $options -notmatch '(?:^|\s)/VERYSILENT(?:\s|$)') {
        throw "Not the registered test uninstaller with interactive confirmation: $command"
    }
    Start-WizardMeasured $file $options '卸载 Kimi Terminal'
}

function Assert-WizardExit([Diagnostics.Process] $Process, [switch] $Cancelled) {
    if (!$Process.WaitForExit(30000)) { throw "Wizard $($Process.Id) did not exit" }
    if (!$Cancelled -and $Process.ExitCode -ne 0) { throw "Wizard failed with exit code $($Process.ExitCode)" }
}

function Assert-InstallState([bool] $Installed) {
    foreach ($path in @($exe, $shortcut, $registration)) {
        if ((Test-Path -LiteralPath $path) -ne $Installed) { throw "Expected present=$Installed for $path" }
    }
}

$installQuestion = '什么身份就敢安装本耄？'
$removeQuestion = '什么身份敢卸载本耄？'
$wizard = Start-TestInstall
Accept-Agreement
Invoke-WizardButton BackToTerms '上一步' '给本耄选个窝'
Invoke-WizardButton TermsNext '下一步'
Invoke-WizardButton Next '下一步'
Invoke-WizardButton Retreat '怕了怕了' $installQuestion
Invoke-WizardButton CloseResult '关闭' '怕了那就退下吧'
Assert-WizardExit $wizard -Cancelled
Assert-InstallState $false
if ((Test-Path -LiteralPath $Dir) -and (Get-ChildItem -LiteralPath $Dir -Force)) {
    throw 'Retreat left files in the install directory'
}

$wizard = Start-TestInstall
Accept-Agreement
Invoke-WizardButton Next '下一步'
Invoke-WizardButton Install '直面哈气' $installQuestion
Invoke-WizardButton Done '完成' '欢迎使用 Kimi Terminal'
Assert-WizardExit $wizard
Assert-InstallState $true
# Read the Unicode Shell link path. WScript.Shell may expose an ANSI/8.3
# spelling of a Chinese path on an English runner. Check the real process too.
$shell = New-Object -ComObject Shell.Application
$item = $shell.NameSpace([IO.Path]::GetDirectoryName($shortcut)).ParseName([IO.Path]::GetFileName($shortcut))
$target = $item.GetLink.Path
Write-Host "Desktop shortcut: '$shortcut' -> '$target', expected '$exe'"
if (!$target -or [IO.Path]::GetFullPath($target) -ne [IO.Path]::GetFullPath($exe)) {
    throw "Interactive shortcut target '$target' does not resolve to '$exe'"
}
$env:KIMI_NATIVE_SMOKE = '1'
$env:SLINT_BACKEND = 'winit-software'
$launch = New-Object System.Diagnostics.ProcessStartInfo
$launch.FileName = $shortcut
$launch.UseShellExecute = $true
$app = [Diagnostics.Process]::Start($launch)
if (!$app) { throw 'No process returned from desktop shortcut' }
$actual = $app.MainModule.FileName
if (!$app.WaitForExit(30000)) { $app.Kill(); throw 'Shortcut launch timed out' }
if ($app.ExitCode -ne 0 -or [IO.Path]::GetFullPath($actual) -ne [IO.Path]::GetFullPath($exe)) {
    throw "Desktop shortcut launched '$actual' with exit code $($app.ExitCode), expected '$exe'"
}
if (!(Test-Path -LiteralPath (Split-Path $marker))) { throw 'Missing portable profile after shortcut launch' }
Remove-Item Env:KIMI_NATIVE_SMOKE
[IO.Directory]::CreateDirectory((Split-Path $marker)) | Out-Null
[IO.File]::WriteAllText($marker, 'preserve')
$personal = @('config\sessions.json', 'config\sessions.json.bak', 'config\secret.key', 'config\known_hosts',
    'config\terminal-schemes\demo.itermcolors', 'config\temp\kimi-terminal-rdp-test.rdp',
    'log\sessions\test_20261225-101010.log')
foreach ($name in $personal) {
    $path = Join-Path $Dir $name
    [IO.Directory]::CreateDirectory((Split-Path $path)) | Out-Null
    if (!(Test-Path -LiteralPath $path)) { [IO.File]::WriteAllBytes($path, [byte[]]::new(32)) }
}
foreach ($name in '4.kma','5.gif') {
    $actual = Get-FileHash -LiteralPath (Join-Path $Dir "maintenance\$name")
    if ($actual.Hash -ne (Get-FileHash -LiteralPath "$PSScriptRoot\media\$name").Hash) {
        throw "Invalid shared animation $name"
    }
}

$wizard = Start-TestUninstall
Invoke-WizardButton Keep '继续直面哈气' $removeQuestion
Invoke-WizardButton CloseResult '关闭' '还敢继续直面本耄？算你识相！'
Assert-WizardExit $wizard -Cancelled
Assert-InstallState $true
foreach ($name in $personal) {
    if (!(Test-Path -LiteralPath (Join-Path $Dir $name))) { throw "Keep removed $name" }
}

$wizard = Start-TestUninstall
Invoke-WizardButton Remove '早看你不顺眼了' $removeQuestion
Assert-ContinuousProgress
Invoke-WizardButton CloseResult '关闭' '伤心，本耄不想再看到你了'
Assert-WizardExit $wizard
Assert-InstallState $false
foreach ($name in ($personal + @('maintenance\5.gif', 'maintenance\4.kma'))) {
    if (Test-Path -LiteralPath (Join-Path $Dir $name)) { throw "Uninstall left $name" }
}
if ([IO.File]::ReadAllText($marker) -cne 'preserve') { throw 'Uninstall touched unrelated files' }
Write-Host 'Terms, install, retreat, keep animation, continuous removal, progress and selective profile cleanup passed.'
