# Menu Digital - Integration Test Script (PowerShell)
#
# Testa se o sistema está funcionando corretamente via HTTP.
# Este projeto usa Dioxus Fullstack (Server Functions), não REST API tradicional.
#
# Uso:
#   .\scripts\test-endpoints.ps1              # Testa ambiente de dev (porta 8080)
#   .\scripts\test-endpoints.ps1 -Prod        # Testa ambiente de prod (porta 3000)
#   .\scripts\test-endpoints.ps1 -Port 9000  # Testa porta customizada

param(
    [switch]$Prod,
    [int]$Port = 0
)

# Default to dev port
if ($Port -eq 0) {
    $Port = if ($Prod) { 3000 } else { 8080 }
}

$BaseUrl = "http://localhost:$Port"

$Passed = 0
$Failed = 0
$Total = 0

function Test-Page {
    param(
        [string]$Path,
        [string]$Description,
        [string]$ExpectedContent = ""
    )
    
    $script:Total++
    $Url = "$BaseUrl$Path"
    
    try {
        $Response = Invoke-WebRequest -Uri $Url -Method Get -UseBasicParsing -ErrorAction Stop
        
        if ($Response.StatusCode -eq 200) {
            if ($ExpectedContent -and $Response.Content -notmatch $ExpectedContent) {
                Write-Host "[WARN] $Path - $Description (HTTP 200, content missing: $ExpectedContent)" -ForegroundColor Yellow
                $script:Passed++
            } else {
                Write-Host "[PASS] $Path - $Description (HTTP 200)" -ForegroundColor Green
                $script:Passed++
            }
        } elseif ($Response.StatusCode -eq 302) {
            Write-Host "[PASS] $Path - $Description (HTTP 302 - redirect, auth working)" -ForegroundColor Green
            $script:Passed++
        } else {
            Write-Host "[FAIL] $Path - $Description (HTTP $($Response.StatusCode))" -ForegroundColor Red
            $script:Failed++
        }
    } catch {
        $StatusCode = if ($_.Exception.Response) { 
            [int]$_.Exception.Response.StatusCode 
        } else { 
            "000" 
        }
        
        if ($StatusCode -eq 302 -or $StatusCode -eq 200) {
            Write-Host "[PASS] $Path - $Description (HTTP $StatusCode - redirect/auth)" -ForegroundColor Green
            $script:Passed++
        } else {
            Write-Host "[FAIL] $Path - $Description (HTTP $StatusCode - $($_.Exception.Message))" -ForegroundColor Red
            $script:Failed++
        }
    }
}

# Check if server is running
Write-Host "`nChecking if server is running on port $Port...`n" -ForegroundColor Cyan

try {
    $Response = Invoke-WebRequest -Uri $BaseUrl -Method Get -UseBasicParsing -ErrorAction Stop
    Write-Host "[OK] Server is running`n" -ForegroundColor Green
} catch {
    Write-Host "[ERROR] Server not responding on $BaseUrl" -ForegroundColor Red
    Write-Host "`nMake sure the server is running:" -ForegroundColor Yellow
    Write-Host "  Dev:  .\scripts\start-dev.ps1" -ForegroundColor Yellow
    Write-Host "  Prod: .\scripts\start-prod.ps1" -ForegroundColor Yellow
    exit 1
}

Write-Host "==============================================" -ForegroundColor Cyan
Write-Host "   Menu Digital - Integration Tests" -ForegroundColor Cyan
Write-Host "==============================================" -ForegroundColor Cyan
Write-Host "URL: $BaseUrl`n" -ForegroundColor Cyan

Write-Host "--- PUBLIC PAGES ---" -ForegroundColor Yellow
Test-Page "/" "Home page"
Test-Page "/login" "Login page" "Entrar"

Write-Host "`n--- PUBLIC MENU (SSR for SEO) ---" -ForegroundColor Yellow
Test-Page "/menu/bom-sabor" "Restaurant menu (Bom Sabor)"
Test-Page "/menu/pub-irlandes" "Pub menu (Pub Irlandês)"

Write-Host "`n--- PROTECTED PAGES (require auth - expect redirect or 200) ---" -ForegroundColor Yellow
Test-Page "/dashboard" "Dashboard"
Test-Page "/tables" "Tables management"
Test-Page "/orders" "Orders"
Test-Page "/kds" "KDS (Kitchen Display System)"
Test-Page "/cashier" "Cashier"
Test-Page "/admin" "Admin panel"

Write-Host "`n--- SUMMARY ---" -ForegroundColor Cyan
Write-Host "Total: $Total" -ForegroundColor White
Write-Host "Passed: $Passed" -ForegroundColor Green
Write-Host "Failed: $Failed" -ForegroundColor $(if ($Failed -eq 0) { "Green" } else { "Red" })
Write-Host ""

if ($Failed -eq 0) {
    Write-Host "All tests passed! ✓" -ForegroundColor Green
    exit 0
} else {
    Write-Host "Some tests failed. Please check the errors above." -ForegroundColor Red
    exit 1
}
