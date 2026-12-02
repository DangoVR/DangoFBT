<#
.SYNOPSIS
Interactive UTF-8 console menu for portable and installed SlimeVR-Rust builds:
manage SteamVR OpenVR drivers, switch between slimevr_rust and slimevr,
configure Windows Firewall rules, and install ESP USB-to-Serial drivers.
#>
[CmdletBinding()]
param()

$ErrorActionPreference = "Continue"
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
[Console]::OutputEncoding = $utf8NoBom
$OutputEncoding = $utf8NoBom

$isZh = (Get-UICulture).Name -like "zh*"
$appDir = Split-Path -Parent $PSScriptRoot
$driverScript = Join-Path $appDir "steamvr-driver.ps1"
$driverDir = Join-Path $appDir "drivers\slimevr_rust"
$fwScript = Join-Path $PSScriptRoot "windows-firewall.ps1"
$espScript = Join-Path $PSScriptRoot "esp-drivers.ps1"

function Pause-Step {
    Write-Host ""
    if ($isZh) {
        Read-Host "按回车键继续" | Out-Null
    } else {
        Read-Host "Press Enter to continue" | Out-Null
    }
}

while ($true) {
    Clear-Host
    if ($isZh) {
        Write-Host "============================================================" -ForegroundColor Cyan
        Write-Host "  SlimeVR-Rust 驱动与系统工具 (便携版 / 安装版通用)" -ForegroundColor Cyan
        Write-Host "============================================================" -ForegroundColor Cyan
    } else {
        Write-Host "============================================================" -ForegroundColor Cyan
        Write-Host "  SlimeVR-Rust Driver & System Tools (Portable / Installed)" -ForegroundColor Cyan
        Write-Host "============================================================" -ForegroundColor Cyan
    }
    Write-Host ""

    if (Test-Path -LiteralPath $driverScript -PathType Leaf) {
        & $driverScript -Action status -DriverDir $driverDir
    }
    if (Test-Path -LiteralPath $fwScript -PathType Leaf) {
        & $fwScript -Action status
    }

    Write-Host ""
    Write-Host "------------------------------------------------------------"
    if ($isZh) {
        Write-Host "  [1] 安装 / 注册并启用 slimevr_rust SteamVR 驱动 (无需管理员)"
        Write-Host "  [2] 移除 / 注销 slimevr_rust SteamVR 驱动 (无需管理员)"
        Write-Host "  [3] 切换为 slimevr_rust 驱动 (启用 Rust、禁用 SlimeVR)"
        Write-Host "  [4] 切换回slimevr 驱动 (启用 SlimeVR、禁用 Rust)"
        Write-Host "  [5] 添加 / 更新 Windows 防火墙例外 [按需请求管理员]"
        Write-Host "  [6] 移除 Windows 防火墙例外 [按需请求管理员]"
        Write-Host "  [7] 安装 ESP USB 串口驱动 (CH340 / CP210x / CH343) [按需请求管理员]"
        Write-Host "  [8] 刷新状态"
        Write-Host "  [0] 退出"
    } else {
        Write-Host "  [1] Register & enable slimevr_rust SteamVR driver (no admin)"
        Write-Host "  [2] Unregister / remove slimevr_rust SteamVR driver (no admin)"
        Write-Host "  [3] Switch to slimevr_rust driver (enable Rust, disable SlimeVR)"
        Write-Host "  [4] Switch back to slimevr driver (enable SlimeVR, disable Rust)"
        Write-Host "  [5] Add / update Windows Firewall exceptions [Admin on demand]"
        Write-Host "  [6] Remove Windows Firewall exceptions [Admin on demand]"
        Write-Host "  [7] Install ESP USB-to-Serial drivers (CH340 / CP210x / CH343) [Admin on demand]"
        Write-Host "  [8] Refresh status"
        Write-Host "  [0] Exit"
    }
    Write-Host "------------------------------------------------------------"

    $choice = Read-Host $(if ($isZh) { "请输入选项编号" } else { "Select an option" })
    Write-Host ""

    switch ($choice.Trim()) {
        "1" {
            & $driverScript -Action register -DriverDir $driverDir
            Pause-Step
        }
        "2" {
            $restore = Read-Host $(if ($isZh) { "是否同时在 SteamVR 中重新启用 SlimeVR slimevr 驱动？(y/N)" } else { "Also re-enable slimevr driver in SteamVR? (y/N)" })
            if ($restore -match "^[yY]") {
                & $driverScript -Action unregister -DriverDir $driverDir -RestoreOfficial
            } else {
                & $driverScript -Action unregister -DriverDir $driverDir
            }
            Pause-Step
        }
        "3" {
            & $driverScript -Action switch-rust -DriverDir $driverDir
            Pause-Step
        }
        "4" {
            & $driverScript -Action switch-official -DriverDir $driverDir
            Pause-Step
        }
        "5" {
            & $fwScript -Action add
            Pause-Step
        }
        "6" {
            & $fwScript -Action remove
            Pause-Step
        }
        "7" {
            & $espScript -Action status
            Write-Host ""
            if ($isZh) {
                Write-Host "  [A] 全部安装 (CH340 + CP210x + CH343)"
                Write-Host "  [1] CH340 / CH341 (NodeMCU v3 / Wemos / SlimeVR)"
                Write-Host "  [2] CP210x (NodeMCU v2 / Silicon Labs)"
                Write-Host "  [3] CH343 / CH9102x (ESP32-C3/S3 等)"
                Write-Host "  [0] 返回"
            } else {
                Write-Host "  [A] Install all (CH340 + CP210x + CH343)"
                Write-Host "  [1] CH340 / CH341 (NodeMCU v3 / Wemos / SlimeVR)"
                Write-Host "  [2] CP210x (NodeMCU v2 / Silicon Labs)"
                Write-Host "  [3] CH343 / CH9102x (ESP32-C3/S3 / newer boards)"
                Write-Host "  [0] Back"
            }
            $espChoice = (Read-Host $(if ($isZh) { "选择要安装的驱动" } else { "Select driver" })).Trim().ToUpperInvariant()
            switch ($espChoice) {
                "A" { & $espScript -Action install -Drivers "all"; Pause-Step }
                "1" { & $espScript -Action install -Drivers "CH340"; Pause-Step }
                "2" { & $espScript -Action install -Drivers "CP210x"; Pause-Step }
                "3" { & $espScript -Action install -Drivers "CH343"; Pause-Step }
                default { }
            }
        }
        "8" { }
        "0" { exit 0 }
        default {
            Write-Warning $(if ($isZh) { "无效选项：$choice" } else { "Invalid option: $choice" })
            Start-Sleep -Seconds 1
        }
    }
}
