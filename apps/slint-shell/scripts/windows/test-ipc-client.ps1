# Send an internal command to an isolated Windows test instance.
function Send-TestIpc([string]$Command) {
    $request = @{ command = $Command } | ConvertTo-Json -Compress
    $client = [IO.Pipes.NamedPipeClientStream]::new('.', $env:TECLOID_PIPE, [IO.Pipes.PipeDirection]::InOut)
    try {
        $client.Connect(2000)
        $bytes = [Text.Encoding]::UTF8.GetBytes($request + "`n")
        $client.Write($bytes, 0, $bytes.Length)
        $client.Flush()
        $reader = [IO.StreamReader]::new($client)
        $reply = $reader.ReadLine()
        if ($reply -cne 'queued') { throw "Test IPC command '$Command' failed: $reply" }
    } finally {
        $client.Dispose()
    }
}

function Test-IpcPipePresent {
    return Test-Path "\\.\pipe\$env:TECLOID_PIPE"
}

function Test-IpcReady {
    try {
        Send-TestIpc 'ping'
        return $true
    } catch {
        return $false
    }
}
