# Send an internal command to an isolated Windows test instance.
function Send-TestIpc([string]$Command) {
    $tokenPath = Join-Path $env:TECLOID_DEV_DIR 'windows\AppData\Roaming\dev.bozonx.tecloid\ipc-token'
    $request = @{ command = $Command; auth = [IO.File]::ReadAllText($tokenPath).Trim() } |
        ConvertTo-Json -Compress
    $client = [Net.Sockets.TcpClient]::new()
    try {
        $client.Connect([Net.IPAddress]::Loopback, [int]$env:TECLOID_PORT)
        $stream = $client.GetStream()
        $stream.ReadTimeout = 2000
        $stream.WriteTimeout = 2000
        $bytes = [Text.Encoding]::UTF8.GetBytes($request + "`n")
        $stream.Write($bytes, 0, $bytes.Length)
        $reader = [IO.StreamReader]::new($stream)
        $reply = $reader.ReadLine()
        if ($reply -cne 'queued') { throw "Test IPC command '$Command' failed: $reply" }
    } finally {
        $client.Dispose()
    }
}

function Test-IpcReady {
    try {
        Send-TestIpc 'ping'
        return $true
    } catch {
        return $false
    }
}
