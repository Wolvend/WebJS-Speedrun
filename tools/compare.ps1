param([Parameter(Mandatory)][string]$Before,[Parameter(Mandatory)][string]$After)
$ErrorActionPreference='Stop'
$rows=foreach($exe in @($Before,$After,$After,$Before)){
  $file=[IO.Path]::GetTempFileName()
  try{
    $process=Start-Process -FilePath $exe -ArgumentList '--benchmark' -WindowStyle Hidden -PassThru -RedirectStandardOutput $file
    $peak=0
    while(!$process.WaitForExit(5)){
      $process.Refresh()
      $peak=[Math]::Max([long]$peak,[long]$process.PeakWorkingSet64)
    }
    if($process.ExitCode){throw "Benchmark failed $exe"}
    $sample=Get-Content -Raw -LiteralPath $file | ConvertFrom-Json
    $sample | Add-Member -NotePropertyName binary -NotePropertyValue $exe
    $sample | Add-Member -NotePropertyName peakMiB -NotePropertyValue ([math]::Round($peak/1MB,2))
    $sample
  }finally{Remove-Item -LiteralPath $file}
}
if(($rows.instances|Sort-Object -Unique).Count -ne 1){throw 'Different scene sizes'}
$rows | ConvertTo-Json