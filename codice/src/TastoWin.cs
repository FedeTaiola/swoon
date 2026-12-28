// Il tasto Windows premuto da solo apre Trova; Win+qualcos'altro (anche Win+E) resta di Windows.
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Threading;

class TastoWin
{
    delegate IntPtr Gancio(int codice, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern IntPtr SetWindowsHookEx(int tipo, Gancio g, IntPtr modulo, int thread);
    [DllImport("user32.dll")] static extern IntPtr CallNextHookEx(IntPtr h, int codice, IntPtr w, IntPtr l);
    [DllImport("kernel32.dll")] static extern IntPtr GetModuleHandle(string n);
    [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte scan, int flag, IntPtr extra);

    static readonly IntPtr NOSTRO = new IntPtr(0x54524F56);   // marca i tasti che mandiamo noi
    readonly Gancio gancio;
    IntPtr maniglia;
    readonly Action<Action> premuto;
    bool giu, solo;
    int chiesto;            // quando abbiamo chiesto alla finestra di aprirsi; 0 = ha risposto

    // premuto riceve l'azione da chiamare appena la finestra risponde
    public TastoWin(Action<Action> premuto)
    {
        this.premuto = premuto;
        gancio = Tasto;
        var filo = new Thread(() =>
        {
            maniglia = SetWindowsHookEx(13 /* WH_KEYBOARD_LL */, gancio, GetModuleHandle(Process.GetCurrentProcess().MainModule.ModuleName), 0);
            Dispatcher.Run();   // il gancio ha bisogno di un giro di messaggi
        }) { IsBackground = true, Priority = ThreadPriority.Highest };
        filo.SetApartmentState(ApartmentState.STA);
        filo.Start();
    }

    IntPtr Tasto(int codice, IntPtr w, IntPtr l)
    {
        // KBDLLHOOKSTRUCT: vkCode, scanCode, flags, time, dwExtraInfo
        if (codice >= 0 && Marshal.ReadIntPtr(l, 16) != NOSTRO)
        {
            var vk = Marshal.ReadInt32(l);
            var su = (Marshal.ReadInt32(l, 8) & 0x80) != 0;
            if (vk == 0x5B || vk == 0x5C)
            {
                if (!su) { if (!giu) { giu = true; solo = true; } }
                else
                {
                    var apri = giu && solo;
                    giu = false;
                    // Finestra bloccata da più di 2 secondi: il tasto torna a Windows, che apre il suo Start.
                    var prima = Volatile.Read(ref chiesto);
                    if (apri && (prima == 0 || Environment.TickCount - prima < 2000))
                    {
                        // Un tasto a vuoto prima del rilascio: così Windows non apre il suo Start.
                        keybd_event(0xE8, 0, 0, NOSTRO);
                        keybd_event(0xE8, 0, 2, NOSTRO);
                        keybd_event((byte)vk, 0, 2 | 1, NOSTRO);
                        if (prima == 0) Volatile.Write(ref chiesto, Environment.TickCount | 1);
                        premuto(() => Volatile.Write(ref chiesto, 0));
                        return new IntPtr(1);
                    }
                }
            }
            else if (!su) solo = false;
        }
        return CallNextHookEx(maniglia, codice, w, l);
    }
}
