using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Reflection;
using System.Runtime.InteropServices;

namespace KimiSetup
{
    // Native STATIC controls can paint synchronously, before the WPF dispatcher,
    // XAML parser or animation decoder has started. No timer or minimum duration.
    sealed class FirstPaint : IDisposable
    {
        const int Width = 326, Height = 104;
        const uint WS_EX_NOACTIVATE = 0x08000000, WS_EX_TOOLWINDOW = 0x80;
        const uint WS_POPUP = 0x80000000, WS_CLIPCHILDREN = 0x02000000;
        const uint WS_CHILD = 0x40000000, WS_VISIBLE = 0x10000000, SS_BITMAP = 14;
        const uint STM_SETIMAGE = 0x172;
        IntPtr window, picture, bitmap;

        FirstPaint() { }

        public static FirstPaint Show(bool removing)
        {
            var card = new FirstPaint();
            try { card.Display(removing); }
            catch (Exception) { card.Dispose(); } // Only the wizard is essential.
            return card;
        }

        void Display(bool removing)
        {
            Point cursor;
            GetCursorPos(out cursor);
            var info = new MonitorInfo { Size = Marshal.SizeOf(typeof(MonitorInfo)) };
            if (!GetMonitorInfoW(MonitorFromPoint(cursor, 2), ref info)) return;
            int cx = info.Work.Left + (info.Work.Right - info.Work.Left) / 2;
            int cy = info.Work.Top + (info.Work.Bottom - info.Work.Top) / 2;
            const uint flags = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
            window = CreateWindowExW(flags, "Static", "KimiFirstPaint", WS_POPUP | WS_CLIPCHILDREN,
                cx, cy, 1, 1, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero);
            if (window == IntPtr.Zero) return;
            float scale = 1;
            try { scale = Math.Max(1f, GetDpiForWindow(window) / 96f); }
            catch (EntryPointNotFoundException) { } // Windows before 10 1607
            int w = (int)Math.Round(Width * scale), h = (int)Math.Round(Height * scale);
            if (!SetWindowPos(window, IntPtr.Zero, cx - w / 2, cy - h / 2, w, h, 0x14))
            {
                Dispose();
                return;
            }
            int arc = (int)(36 * scale);
            IntPtr region = CreateRoundRectRgn(0, 0, w + 1, h + 1, arc, arc);
            if (region != IntPtr.Zero && SetWindowRgn(window, region, false) == 0)
                DeleteObject(region); // On success the window owns its region.

            using (var card = new Bitmap(w, h, PixelFormat.Format24bppRgb))
            {
                using (var g = Graphics.FromImage(card)) Draw(g, scale, removing);
                bitmap = card.GetHbitmap();
            }
            picture = CreateWindowExW(0, "Static", null, WS_CHILD | WS_VISIBLE | SS_BITMAP,
                0, 0, w, h, window, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero);
            if (picture == IntPtr.Zero || bitmap == IntPtr.Zero) { Dispose(); return; }
            SendMessageW(picture, STM_SETIMAGE, IntPtr.Zero, bitmap);
            // Avoid ShowWindow's first-call STARTUPINFO overrides. Put this card
            // in the normal z-order with SWP_SHOWWINDOW | NOACTIVATE | NOSIZE | NOMOVE.
            if (!SetWindowPos(window, IntPtr.Zero, 0, 0, 0, 0, 0x53)) { Dispose(); return; }
            RedrawWindow(window, IntPtr.Zero, IntPtr.Zero, 0x181); // invalidate + children + update now
        }

        static void Draw(Graphics g, float scale, bool removing)
        {
            g.ScaleTransform(scale, scale);
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = TextRenderingHint.ClearTypeGridFit;
            g.Clear(Color.FromArgb(255, 248, 235));
            using (var honey = new SolidBrush(Color.FromArgb(255, 203, 133)))
            using (var ink = new SolidBrush(Color.FromArgb(66, 39, 24)))
            using (var rust = new SolidBrush(Color.FromArgb(164, 56, 20)))
            using (var brand = new Font("Segoe UI", 20, FontStyle.Bold, GraphicsUnit.Pixel))
            using (var line = new Font("Microsoft YaHei UI", 14, FontStyle.Regular, GraphicsUnit.Pixel))
            {
                g.FillEllipse(honey, 13, 11, 82, 82);
                g.FillEllipse(Brushes.White, 16, 14, 76, 76);
                using (var stream = Assembly.GetExecutingAssembly().GetManifestResourceStream("surprise.jpg"))
                using (var cat = Image.FromStream(stream))
                using (var circle = new GraphicsPath())
                {
                    circle.AddEllipse(18, 16, 72, 72);
                    g.SetClip(circle);
                    g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                    g.DrawImage(cat, 18, 16, 72, 72);
                    g.ResetClip();
                }
                g.DrawString("Kimi Terminal", brand, ink, 105, 20);
                g.DrawString(removing ? "要拆本耄的窝？先哈为敬！" : "哈！本耄来监工了。", line, rust, 106, 57);
                g.TranslateTransform(288, 33);
                g.RotateTransform(22);
                g.FillEllipse(honey, -8, -1, 16, 11);
                g.FillEllipse(honey, -12, -7, 5, 7);
                g.FillEllipse(honey, -6, -12, 5, 8);
                g.FillEllipse(honey, 1, -12, 5, 8);
                g.FillEllipse(honey, 7, -7, 5, 7);
            }
        }

        public void Dispose()
        {
            if (window == IntPtr.Zero) return;
            try
            {
                if (picture != IntPtr.Zero)
                {
                    IntPtr old = SendMessageW(picture, STM_SETIMAGE, IntPtr.Zero, IntPtr.Zero);
                    if (old != IntPtr.Zero && old != bitmap) DeleteObject(old);
                }
                DestroyWindow(window);
                if (bitmap != IntPtr.Zero) DeleteObject(bitmap);
            }
            catch (Exception) { }
            window = picture = bitmap = IntPtr.Zero;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct Rect { public int Left, Top, Right, Bottom; }
        [StructLayout(LayoutKind.Sequential)]
        struct MonitorInfo { public int Size; public Rect Monitor, Work; public uint Flags; }

        [DllImport("user32.dll")] static extern bool GetCursorPos(out Point point);
        [DllImport("user32.dll")] static extern IntPtr MonitorFromPoint(Point point, uint flags);
        [DllImport("user32.dll", ExactSpelling = true)] static extern bool GetMonitorInfoW(IntPtr monitor, ref MonitorInfo info);
        [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr hwnd);
        [DllImport("user32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
        static extern IntPtr CreateWindowExW(uint flags, string type, string title, uint style, int x,
            int y, int w, int h, IntPtr parent, IntPtr menu, IntPtr instance, IntPtr param);
        [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x,
            int y, int width, int height, uint flags);
        [DllImport("user32.dll")] static extern int SetWindowRgn(IntPtr hwnd, IntPtr region, bool draw);
        [DllImport("user32.dll", ExactSpelling = true)] static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
        [DllImport("user32.dll")] static extern bool RedrawWindow(IntPtr hwnd, IntPtr rect, IntPtr region, uint flags);
        [DllImport("user32.dll")] static extern bool DestroyWindow(IntPtr hwnd);
        [DllImport("gdi32.dll")] static extern IntPtr CreateRoundRectRgn(int left, int top, int right,
            int bottom, int ellipseWidth, int ellipseHeight);
        [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr handle);
    }
}
