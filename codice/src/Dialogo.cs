// Finestre "Salva" e "Apri" di Windows: le porta nella cartella scelta, senza sostituirle.
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

static class Dialogo
{
    delegate bool Figlio(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr h, Figlio f, IntPtr l);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern IntPtr GetParent(IntPtr h);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern bool IsWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] static extern IntPtr GetDlgItem(IntPtr h, int id);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr h, int msg, IntPtr w, string l);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr h, int msg, IntPtr w, StringBuilder l);
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, int msg, IntPtr w, IntPtr l);

    static string Classe(IntPtr h)
    {
        var s = new StringBuilder(64);
        GetClassName(h, s, 64);
        return s.ToString();
    }

    // La casella "Nome file": un Edit visibile dentro un ComboBox, con la vista file nella stessa finestra.
    static IntPtr Casella(IntPtr dialogo)
    {
        if (dialogo == IntPtr.Zero || Classe(dialogo) != "#32770") return IntPtr.Zero;
        var edit = IntPtr.Zero;
        var vista = false;
        EnumChildWindows(dialogo, (h, l) =>
        {
            var c = Classe(h);
            if (c == "DUIViewWndClassName") vista = true;
            if (edit == IntPtr.Zero && c == "Edit" && IsWindowVisible(h) && Classe(GetParent(h)) == "ComboBox") edit = h;
            return true;
        }, IntPtr.Zero);
        return vista ? edit : IntPtr.Zero;
    }

    public static bool E(IntPtr finestra) { return Casella(finestra) != IntPtr.Zero; }

    // Scrive il percorso nella casella, preme OK (che per una cartella vuol dire "entra") e rimette il nome di prima.
    public static bool Vai(IntPtr dialogo, string percorso)
    {
        var edit = Casella(dialogo);
        if (!IsWindow(dialogo) || edit == IntPtr.Zero) return false;
        var cartella = System.IO.Directory.Exists(percorso);
        var prima = new StringBuilder(1024);
        SendMessage(edit, 0x0D /* WM_GETTEXT */, new IntPtr(1024), prima);
        SetForegroundWindow(dialogo);
        SendMessage(edit, 0x0C /* WM_SETTEXT */, IntPtr.Zero, cartella ? percorso.TrimEnd('\\') + "\\" : percorso);
        PostMessage(dialogo, 0x111 /* WM_COMMAND */, new IntPtr(1 /* IDOK */), GetDlgItem(dialogo, 1));
        if (cartella)
            new Thread(() =>
            {
                Thread.Sleep(350);
                if (IsWindow(edit)) SendMessage(edit, 0x0C, IntPtr.Zero, prima.ToString());
            }) { IsBackground = true }.Start();
        return true;
    }
}
