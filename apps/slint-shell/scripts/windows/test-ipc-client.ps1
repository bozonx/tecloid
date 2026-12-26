# Send an internal command to an isolated Windows test instance.
function Send-TestIpc([string]$Command) {
    $request = @{ command = $Command } | ConvertTo-Json -Compress
    $client = [IO.Pipes.NamedPipeClientStream]::new('.', $env:TECLOID_PIPE, [IO.Pipes.PipeDirection]::InOut, [IO.Pipes.PipeOptions]::Asynchronous)
    try {
        $client.Connect(2000)
        $bytes = [Text.Encoding]::UTF8.GetBytes($request + "`n")
        $client.Write($bytes, 0, $bytes.Length)
        $client.Flush()
        $reader = [IO.StreamReader]::new($client)
        $task = $reader.ReadLineAsync()
        if (-not $task.Wait(2000)) { throw "Test IPC command '$Command' timed out" }
        $reply = $task.Result
        # The shell can exit after dispatching quit but before writing its reply.
        if ($reply -cne 'queued' -and -not ($Command -ceq 'quit' -and $null -eq $reply)) {
            throw "Test IPC command '$Command' failed: $reply"
        }
    } finally {
        $client.Dispose()
    }
}

function Test-IpcPipePresent {
    return @([IO.Directory]::GetFiles('\\.\pipe\', $env:TECLOID_PIPE)).Count -gt 0
}

function Test-IpcReady {
    try {
        Send-TestIpc 'ping'
        return $true
    } catch {
        return $false
    }
}
