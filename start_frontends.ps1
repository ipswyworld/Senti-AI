# Senti AI Frontends Launcher (Persistent Background Jobs)
# Runs all 7 frontends concurrently on designated ports as background jobs.

Write-Host "Starting all Senti AI V2 Frontends in background jobs..." -ForegroundColor Cyan

# Start all portals as jobs
$j1 = Start-Job -ScriptBlock { cd c:\Users\LENOVO\Desktop\senti_v2\web\personal; npm run dev -- --port 5173 }
$j2 = Start-Job -ScriptBlock { cd c:\Users\LENOVO\Desktop\senti_v2\web\business; npm run dev -- --port 5174 }
$j3 = Start-Job -ScriptBlock { cd c:\Users\LENOVO\Desktop\senti_v2\web\institutional; npm run dev -- --port 5175 }
$j4 = Start-Job -ScriptBlock { cd c:\Users\LENOVO\Desktop\senti_v2\web\developers; npm run dev -- --port 5176 }
$j5 = Start-Job -ScriptBlock { cd c:\Users\LENOVO\Desktop\senti_v2\web\superadmin; npm run dev -- --port 5177 }
$j6 = Start-Job -ScriptBlock { cd c:\Users\LENOVO\Desktop\senti_v2\web\marketplace; npm run dev -- --port 5178 }
$j7 = Start-Job -ScriptBlock { cd c:\Users\LENOVO\Desktop\senti_v2\web\landing; npm run dev -- --port 5179 }

Write-Host "All 7 frontends launched in background jobs!" -ForegroundColor Cyan
Write-Host "Personal:      http://localhost:5173" -ForegroundColor Yellow
Write-Host "Business:      http://localhost:5174" -ForegroundColor Yellow
Write-Host "Institutional: http://localhost:5175" -ForegroundColor Yellow
Write-Host "Developers:    http://localhost:5176" -ForegroundColor Yellow
Write-Host "Superadmin:    http://localhost:5177" -ForegroundColor Yellow
Write-Host "Marketplace:   http://localhost:5178" -ForegroundColor Yellow
Write-Host "Landing Page:  http://localhost:5179" -ForegroundColor Yellow

# Keep the parent script session alive so background jobs persist
Write-Host "Keeping parent session alive. Press Ctrl+C in terminal or kill the task to stop them."
while ($true) {
    Start-Sleep -Seconds 5
}
