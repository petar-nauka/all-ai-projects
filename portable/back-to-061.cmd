@echo off
rem The way back from a version with form 19 or a later one to 0.6.1, or to one between them with form 18. Nothing is deleted.
rem   back-to-061.cmd [data folder [folder of the shortcuts]]     without them: %LOCALAPPDATA%\Project Desk and the Start menu
rem It moves the database of that version aside with its two companions, and puts the copy that it made of 0.6.1 in its place.
rem The same for the database of the tasks, when that has a later form too.
setlocal disabledelayedexpansion
for /f "tokens=2 delims=:" %%a in ('chcp') do set "before=%%a"
chcp 65001 >nul
set "BACK_FILE=%~f0"
set "BACK_DATA=%~1"
set "BACK_MENU=%~2"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -Command "$t = [IO.File]::ReadAllText($env:BACK_FILE, [Text.Encoding]::UTF8); & ([ScriptBlock]::Create($t.Substring($t.LastIndexOf('#POWERSHELL#') + 12)))"
set "code=%errorlevel%"
echo.
echo Натисни клавиш, за да затвориш този прозорец.  /  Press a key to close this window.
pause >nul
chcp %before% >nul
exit /b %code%
#POWERSHELL#
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object Text.UTF8Encoding $false
# The name of the program now: words/name.mjs changes it here too. PowerShell knows no capitals: no other variable may be called $name.
$NAME = 'All AI Projects'
$BASE_NAME = 'project-desk.sqlite'
$ASIDES = 'от новата версия', 'from the new version'
$PART_NAME = 'back-to-061.part'
# The form of 0.6.1.
$OLD_FORM = 18
# The last form in CHANGES of desk-core/src/projects.rs. A test compares the two.
$NEWEST_FORM = 19
$COPY_NAME = "^form-$OLD_FORM-copy-(\d+)\.sqlite`$"
# The tasks have a database of their own, with forms of its own: CHANGES of desk-tasks/src/store.rs.
$TASKS_NAME = 'tasks.sqlite'
$TASKS_PART = 'back-to-061-tasks.part'
# That of 0.6.1. While both are the same the tasks stay as they are.
$TASKS_OLD = 3
$TASKS_NEWEST = 3
$TASKS_COPY = "^form-$TASKS_OLD-copy-(\d+)\.sqlite`$"

# The language of the program is in a small file beside the data; without it the data are from before the choice, in Bulgarian.
# In PowerShell the quotation marks of both languages end a text in "...": a text with them stands in '...'.
$english = $false
function Say($bg, $en) { if ($english) { $en } else { $bg } }
function Write-Line($words) { [Console]::Out.WriteLine($words) }
function Write-Both($bg, $en) { Write-Line (Say $bg $en) }
function Stop-Here($bg, $en) { Write-Both $bg $en; Write-Both 'Нищо в данните не е променено.' 'Nothing in the data has been changed.'; exit 1 }

# The first page of a database: its form, and whether the file has as many pages as it says.
function Read-Head([byte[]]$b, [long]$length) {
  if ($b.Length -lt 100 -or [Text.Encoding]::ASCII.GetString($b, 0, 15) -ne 'SQLite format 3') { return $null }
  $page = [int]$b[16] * 256 + $b[17]; if ($page -eq 1) { $page = 65536 }
  $four = { param($at) ([long]$b[$at] -shl 24) + ([long]$b[$at + 1] -shl 16) + ([long]$b[$at + 2] -shl 8) + $b[$at + 3] }
  return @{ form = (& $four 60); whole = ($length -eq $page * (& $four 28)) }
}
function Read-Start($file, $count) {
  $s = New-Object IO.FileStream $file, 'Open', 'Read', 'ReadWrite'
  try { $b = New-Object byte[] $count; $n = $s.Read($b, 0, $count); if ($n -lt $count) { [Array]::Resize([ref]$b, $n) }; return , $b } finally { $s.Dispose() }
}
function Get-Head($file) { Read-Head (Read-Start $file 100) (Get-Item -LiteralPath $file).Length }
# What was written last may still wait in the -wal: then the first page there is the newer one.
function Get-Form($file) {
  $head = Get-Head $file
  if ($null -eq $head) { return $null }
  $form = $head.form
  $wal = "$file-wal"
  if ((Test-Path -LiteralPath $wal) -and (Get-Item -LiteralPath $wal).Length -gt 32) {
    $b = [IO.File]::ReadAllBytes($wal)
    $page = ([int]$b[8] -shl 24) + ([int]$b[9] -shl 16) + ([int]$b[10] -shl 8) + $b[11]
    for ($at = 32; $page -gt 0 -and $at + 24 + $page -le $b.Length; $at += 24 + $page) {
      if ([BitConverter]::ToInt64($b, $at + 8) -ne [BitConverter]::ToInt64($b, 16)) { break }
      if ($b[$at] -eq 0 -and $b[$at + 1] -eq 0 -and $b[$at + 2] -eq 0 -and $b[$at + 3] -eq 1) {
        $first = New-Object byte[] 100
        [Array]::Copy($b, $at + 24, $first, 0, 100)
        $form = (Read-Head $first 0).form
      }
    }
  }
  return $form
}
# A file that some program holds cannot be opened for one alone.
function Test-Free($file) {
  if (-not (Test-Path -LiteralPath $file)) { return $true }
  try { (New-Object IO.FileStream $file, 'Open', 'ReadWrite', 'None').Dispose(); return $true } catch { return $false }
}
# The last whole copy of an older form.
function Get-Copy($folder, $pattern) {
  if (-not (Test-Path -LiteralPath $folder)) { return $null }
  Get-ChildItem -LiteralPath $folder -File | Where-Object { $_.Name -match $pattern } | Sort-Object { [int]($_.Name -replace $pattern, '$1') } | Select-Object -Last 1
}
# Moves a database with its companions aside, and remembers each.
function Move-Aside($each) {
  foreach ($end in '', '-wal', '-shm') {
    $file = Join-Path $data "$each$end"
    if (Test-Path -LiteralPath $file) {
      [IO.File]::Move($file, (Join-Path $aside "$each$end"))
      [void]$moved.Add("$each$end")
    }
  }
}
function Get-Sum($file) { (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash }

# Moves the shortcut of the new version aside, when it opens this program. What went wrong here is said and stops nothing: the data are back.
function Move-Shortcut($link, $aside) {
  if (-not $link -or -not (Test-Path -LiteralPath $link)) { return '' }
  $file = Split-Path $link -Leaf
  try {
    $opens = (New-Object -ComObject WScript.Shell).CreateShortcut($link).TargetPath
    if (-not $opens -or (Split-Path $opens -Leaf) -ne 'project-desk.exe') { return '' }
    $to = Join-Path $aside $file
    for ($n = 2; Test-Path -LiteralPath $to; $n++) { $to = Join-Path $aside "$NAME ($n).lnk" }
    [IO.File]::Move($link, $to)
    return Say "Прекият път $NAME от менюто Старт е преместен там, където е и базата: иначе с него би пуснал новата версия." "The shortcut $NAME of the Start menu has been moved to where the database is: otherwise it would start the new version."
  } catch { return Say "Прекият път $NAME остана в менюто Старт ($($_.Exception.Message)). Не го натискай: той пуска новата версия. Изтрий го оттам: $link" "The shortcut $NAME is still in the Start menu ($($_.Exception.Message)). Do not press it: it starts the new version. Delete it there: $link" }
}

# A list and no array: the function adds to this very one.
$moved = New-Object Collections.ArrayList
$placed = $false
try {
  $own = -not $env:BACK_DATA
  $data = if ($own) { Join-Path $env:LOCALAPPDATA 'Project Desk' } else { $env:BACK_DATA.TrimEnd('\') }
  $base = Join-Path $data $BASE_NAME
  $copies = Join-Path $data 'database-copies'
  # The older one makes this shortcut again, or turns it to itself, when it is started. Until then a press on it would start the new version.
  $menu = if ($env:BACK_MENU) { $env:BACK_MENU } elseif ($own) { [Environment]::GetFolderPath('Programs') } else { '' }
  $link = if ($menu) { Join-Path $menu "$NAME.lnk" } else { '' }
  $kept = Join-Path $data 'language.txt'
  $english = if (Test-Path -LiteralPath $data) { (Test-Path -LiteralPath $kept) -and [IO.File]::ReadAllText($kept).Trim() -eq 'en' } else { (Get-UICulture).TwoLetterISOLanguageName -ne 'bg' }
  Write-Both "Връщане на данните на $NAME към 0.6.1." "Taking the data of $NAME back to 0.6.1."
  Write-Both "Папката с данните: $data" "The folder of the data: $data"
  Write-Line ''
  if (-not (Test-Path -LiteralPath $data)) { Stop-Here 'Такава папка няма.' 'There is no such folder.' }

  $running = $own -and (Get-Process -Name 'project-desk' -ErrorAction SilentlyContinue)
  $all = foreach ($each in $BASE_NAME, $TASKS_NAME) { foreach ($end in '', '-wal', '-shm') { "$each$end" } }
  $held = $all | Where-Object { -not (Test-Free (Join-Path $data $_)) }
  if ($running -or $held) { Stop-Here 'Програмата още работи. Щракни иконата ѝ при часовника с десния бутон, избери „Спри всичко и затвори“, изчакай малко и пусни това пак.' 'The app is still running. Right-click its icon by the clock, choose “Stop everything and close”, wait a little and start this again.' }

  # An earlier try that was cut off: its folder holds the part.
  $aside = Get-ChildItem -LiteralPath $data -Directory | Where-Object { $at = $_.FullName; $folder = $_.Name; ($ASIDES | Where-Object { $folder.StartsWith($_) }) -and ($PART_NAME, $TASKS_PART | Where-Object { Test-Path -LiteralPath (Join-Path $at $_) }) } | Select-Object -First 1 -ExpandProperty FullName
  $copy = Get-Copy $copies $COPY_NAME

  # The tasks: they go back only when they have the later form, or when an earlier try has moved them already.
  $tasks = Join-Path $data $TASKS_NAME
  $tasksForm = if (Test-Path -LiteralPath $tasks) { Get-Form $tasks } else { $null }
  if ($tasksForm -gt $TASKS_NEWEST) { Stop-Here "Задачите са от още по-нова версия (форма $tasksForm)." "The tasks are from a still newer version (form $tasksForm)." }
  $cut = $aside -and -not (Test-Path -LiteralPath $tasks) -and (Test-Path -LiteralPath (Join-Path $aside $TASKS_NAME))
  $ofTasks = $cut -or $tasksForm -gt $TASKS_OLD
  $tasksCopy = if ($ofTasks) { Get-Copy (Join-Path $data 'tasks-copies') $TASKS_COPY } else { $null }
  if ($tasksCopy) {
    $head = Get-Head $tasksCopy.FullName
    if ($null -eq $head -or -not $head.whole -or $head.form -ne $TASKS_OLD) { Stop-Here "Копието на задачите не е цяло: $($tasksCopy.FullName)" "The copy of the tasks is not whole: $($tasksCopy.FullName)" }
  }
  $ofBase = $true
  $goesOn = $aside -and (Test-Path -LiteralPath (Join-Path $aside $BASE_NAME))
  if ($goesOn -and (Test-Path -LiteralPath $base)) { Stop-Here "Предишно връщане е прекъснато, а после програмата е пускана. Не прави нищо повече с папката и покажи това съобщение на Claude Code. Базата на 0.6.1 е в: $aside" "An earlier way back was cut short, and the app was started after it. Do nothing more with the folder and show this message to Claude Code. The database for 0.6.1 is in: $aside" }
  if (-not $goesOn) {
    if (-not (Test-Path -LiteralPath $base)) { Stop-Here "В папката няма $BASE_NAME." "There is no $BASE_NAME in the folder." }
    $form = Get-Form $base
    if ($form -eq $OLD_FORM -and $ofTasks) { $ofBase = $false }
    elseif ($form -eq $OLD_FORM) {
      # Only the form is read here. A -wal that was left beside a copy put by hand harms it, and the form stays.
      $where = if ($copy) { Say " Цялото копие от преди новата версия е тук: $($copy.FullName)" " The whole copy from before the new version is here: $($copy.FullName)" } else { '' }
      Stop-Here "Базата вече е във вида за 0.6.1 и няма какво да се връща. Дали е здрава, оттук не се вижда: ако при връщане на ръка до нея е останал $BASE_NAME-wal, може да е повредена. Ако 0.6.1 показва грешка в базата, затвори я, не трий нищо и покажи това съобщение на Claude Code.$where" "The database already has the form for 0.6.1, and there is nothing to take back. Whether it is sound cannot be seen from here: if $BASE_NAME-wal was left beside it when you went back by hand, it may be damaged. If 0.6.1 shows an error in the database, close it, delete nothing and show this message to Claude Code.$where"
    }
    if ($ofBase -and ($form -le $OLD_FORM -or $form -gt $NEWEST_FORM)) { Stop-Here "Тези данни не са от версията след 0.6.1 (форма $form, а тук се очаква от $($OLD_FORM + 1) до $NEWEST_FORM)." "These data are not from the version after 0.6.1 (form $form, and here it has to be from $($OLD_FORM + 1) to $NEWEST_FORM)." }
  }
  if ($ofBase) {
    if (-not $copy) { Stop-Here "Няма копие от 0.6.1 в: $copies" "There is no copy from 0.6.1 in: $copies" }
    $head = Get-Head $copy.FullName
    if ($null -eq $head -or -not $head.whole -or $head.form -ne $OLD_FORM) { Stop-Here "Копието не е цяло: $($copy.FullName)" "The copy is not whole: $($copy.FullName)" }
    Write-Both "Копието е от $($copy.LastWriteTime.ToString('dd.MM.yyyy, HH:mm')): $($copy.Name)" "The copy is from $($copy.LastWriteTime.ToString('dd.MM.yyyy, HH:mm')): $($copy.Name)"
    Write-Both 'Списъкът с проекти, сесии и акаунти ще е такъв, какъвто е бил тогава. Добавеното и преименуваното след това няма да е в него.' 'The list of projects, sessions and accounts will be as it was then. What you have added or renamed since is not in it.'
  } else { Write-Both 'Списъкът с проекти, сесии и акаунти вече е за 0.6.1 и не се пипа. Връщат се само задачите.' 'The list of projects, sessions and accounts is already the one for 0.6.1 and is not touched. Only the tasks go back.' }
  if ($tasksCopy) { Write-Both "Задачите ще са такива, каквито са били на $($tasksCopy.LastWriteTime.ToString('dd.MM.yyyy, HH:mm')). Направеното в тях след това няма да е в списъка." "The tasks will be as they were on $($tasksCopy.LastWriteTime.ToString('dd.MM.yyyy, HH:mm')). What was done in them since is not in the list." }
  elseif ($ofTasks) { Write-Both 'Задачите са правени само с новата версия и 0.6.1 не може да ги прочете. Списъкът им ще е празен.' 'The tasks were made only with the new version, and 0.6.1 cannot read them. Their list will be empty.' }
  else { Write-Both 'Задачите остават.' 'The tasks stay.' }
  Write-Both 'Файловете в проектите, черновите и ключовете остават. Нищо не се трие.' 'The files in the projects, the drafts and the keys stay. Nothing is deleted.'
  # 0.6.1 knows nothing of them. Their folders, and what was not taken, stay where they are.
  $separate = Join-Path $data 'copies'
  if ((Test-Path -LiteralPath $separate) -and (Get-ChildItem -LiteralPath $separate -Directory)) {
    Write-Both "Има отделни копия на проекти, в: $separate" "There are separate copies of projects, in: $separate"
    Write-Both '0.6.1 не ги показва, а сесиите в тях няма да са в списъка. Ако искаш нещо от тях, затвори този прозорец, пусни новата версия и го вземи от „Отделни копия…“.' '0.6.1 does not show them, and the sessions in them will not be in the list. If you want something from them, close this window, start the new version and take it from “Separate copies…”.'
  }
  Write-Line ''
  Write-Both 'Натисни Enter, за да продължиш, или затвори този прозорец.' 'Press Enter to go on, or close this window.'
  if ($null -eq [Console]::In.ReadLine()) { Stop-Here 'Не е потвърдено.' 'It was not confirmed.' }

  if (-not $aside) {
    $aside = Join-Path $data (Say $ASIDES[0] $ASIDES[1])
    for ($n = 2; Test-Path -LiteralPath $aside; $n++) { $aside = Join-Path $data "$(Say $ASIDES[0] $ASIDES[1]) ($n)" }
    [void][IO.Directory]::CreateDirectory($aside)
  }
  # First the copy of the copy, whole and read again; only then is anything moved.
  $part = Join-Path $aside $PART_NAME
  $tasksPart = Join-Path $aside $TASKS_PART
  $pairs = @()
  if ($ofBase) { $pairs += , @($copy.FullName, $part) }
  if ($tasksCopy) { $pairs += , @($tasksCopy.FullName, $tasksPart) }
  foreach ($pair in $pairs) {
    [IO.File]::Copy($pair[0], $pair[1], $true)
    if ((Get-Sum $pair[1]) -ne (Get-Sum $pair[0])) { Stop-Here 'Копието не можа да се запише цяло.' 'The copy could not be written whole.' }
  }
  # Once more, in case it was started while the question stood here.
  if ($all | Where-Object { -not (Test-Free (Join-Path $data $_)) }) { Stop-Here 'Програмата беше пусната междувременно. Затвори я и пусни това пак.' 'The app was started meanwhile. Close it and start this again.' }
  # The tasks first: as long as the list of the projects is not back, this can be started again.
  if ($ofTasks) {
    Move-Aside $TASKS_NAME
    if ($tasksCopy) { [IO.File]::Move($tasksPart, $tasks); $placed = $true }
  }
  if ($ofBase) {
    Move-Aside $BASE_NAME
    [IO.File]::Move($part, $base)
  }
  $about = Move-Shortcut $link $aside
  Write-Line ''
  Write-Both 'Готово. Направено е това:' 'Done. This was done:'
  $done = @(Say "Данните на новата версия са преместени в: $aside" "The data of the new version were moved to: $aside")
  if ($ofBase) { $done += Say "На мястото на базата е сложено копието $($copy.Name). Самото копие си стои и в database-copies." "The copy $($copy.Name) was put in the place of the database. The copy itself is still in database-copies too." }
  if ($tasksCopy) { $done += Say "На мястото на задачите е сложено копието $($tasksCopy.Name). Самото копие си стои и в tasks-copies." "The copy $($tasksCopy.Name) was put in the place of the tasks. The copy itself is still in tasks-copies too." }
  if ($about) { $done += $about }
  for ($n = 0; $n -lt $done.Count; $n++) { Write-Line "$($n + 1). $($done[$n])" }
  Write-Line ''
  Write-Both 'Сега пусни 0.6.1. Не пускай новата версия: тя пак ще допълни данните.' 'Now start 0.6.1. Do not start the new version: it would add to the data again.'
  exit 0
} catch {
  $why = $_.Exception.Message
  $stuck = @()
  if ($placed) { try { [IO.File]::Move($tasks, $tasksPart) } catch { $stuck += $TASKS_NAME } }
  foreach ($each in $moved) {
    try { [IO.File]::Move((Join-Path $aside $each), (Join-Path $data $each)) } catch { $stuck += $each }
  }
  Write-Both "Не стана: $why" "It did not work: $why"
  if ($stuck) { Write-Both "Не можаха да се върнат на място: $($stuck -join ', '). Те са в: $aside. Не пускай програмата и покажи това съобщение на Claude Code." "These could not be put back in their place: $($stuck -join ', '). They are in: $aside. Do not start the app, and show this message to Claude Code." }
  else { Write-Both 'Нищо в данните не е променено.' 'Nothing in the data has been changed.' }
  exit 1
}
