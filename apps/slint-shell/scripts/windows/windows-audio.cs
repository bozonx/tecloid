// Test-only Core Audio endpoint observer for mapped Windows media keys.
using System;
using System.Runtime.InteropServices;

public static class TecloidAudio
{
    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")]
    private class Enumerator { }

    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface IDeviceEnumerator
    {
        void EnumAudioEndpoints();
        [PreserveSig] int GetDefaultAudioEndpoint(int flow, int role, out IDevice device);
    }

    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface IDevice
    {
        void Activate(ref Guid iid, int context, IntPtr activationParams,
                      [MarshalAs(UnmanagedType.IUnknown)] out object instance);
    }

    [ComImport, Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface IEndpointVolume
    {
        void RegisterControlChangeNotify();
        void UnregisterControlChangeNotify();
        void GetChannelCount();
        void SetMasterVolumeLevel();
        void SetMasterVolumeLevelScalar(float level, ref Guid context);
        void GetMasterVolumeLevel();
        void GetMasterVolumeLevelScalar(out float level);
        void SetChannelVolumeLevel();
        void SetChannelVolumeLevelScalar();
        void GetChannelVolumeLevel();
        void GetChannelVolumeLevelScalar();
        void SetMute([MarshalAs(UnmanagedType.Bool)] bool muted, ref Guid context);
        void GetMute([MarshalAs(UnmanagedType.Bool)] out bool muted);
    }

    public sealed class State
    {
        public float level { get; set; }
        public bool muted { get; set; }
    }

    public static State ReadOrSet(bool set, float level, bool muted)
    {
        var enumerator = (IDeviceEnumerator)new Enumerator();
        try {
            IDevice device;
            // eRender, eConsole. E_NOTFOUND means this guest has no render device.
            int result = enumerator.GetDefaultAudioEndpoint(0, 0, out device);
            if (result == unchecked((int)0x80070490)) return null;
            Marshal.ThrowExceptionForHR(result);
            try {
                Guid iid = typeof(IEndpointVolume).GUID;
                object instance;
                device.Activate(ref iid, 23, IntPtr.Zero, out instance);
                try {
                    var endpoint = (IEndpointVolume)instance;
                    if (set) {
                        Guid context = Guid.Empty;
                        endpoint.SetMasterVolumeLevelScalar(level, ref context);
                        endpoint.SetMute(muted, ref context);
                    }
                    endpoint.GetMasterVolumeLevelScalar(out level);
                    endpoint.GetMute(out muted);
                    return new State { level = level, muted = muted };
                } finally { Marshal.ReleaseComObject(instance); }
            } finally { Marshal.ReleaseComObject(device); }
        } finally { Marshal.ReleaseComObject(enumerator); }
    }
}
