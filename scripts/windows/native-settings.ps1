function Set-NativeSetting([string] $file, [string] $section, [string] $platform, [hashtable] $values) {
    $settings = [pscustomobject]@{}
    if (Test-Path -LiteralPath $file) { $settings = Get-Content -Raw -LiteralPath $file | ConvertFrom-Json }
    if ($null -eq $settings.PSObject.Properties[$section]) {
        $settings | Add-Member -NotePropertyName $section -NotePropertyValue ([pscustomobject]@{})
    }
    $group = $settings.$section
    if ($null -eq $group.PSObject.Properties[$platform]) {
        $group | Add-Member -NotePropertyName $platform -NotePropertyValue ([pscustomobject]@{})
    }
    foreach ($name in $values.Keys) {
        $group.$platform | Add-Member -NotePropertyName $name -NotePropertyValue $values[$name] -Force
    }
    $text = ConvertTo-Json -InputObject $settings -Depth 32
    [IO.File]::WriteAllText($file, $text, [Text.UTF8Encoding]::new($false))
}

function Set-WindowsSigning([string] $project, [string] $certificate, [string] $publisher, [string] $passwordFile) {
    Set-NativeSetting (Join-Path $project 'application.local.json') 'signing' 'windows' @{ certificate = $certificate; certificatePasswordFile = $passwordFile }
    Set-NativeSetting (Join-Path $project 'client\manifest.json') 'native' 'windows' @{ publisher = $publisher }
}
