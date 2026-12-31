// Compiled with the Windows .NET Framework compiler. No WebView or network assets.
using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using Microsoft.Win32;
using Gdi = System.Drawing;
using Imaging = System.Drawing.Imaging;
using Forms = System.Windows.Forms;

[assembly: AssemblyTitle("Kimi Terminal")]
[assembly: AssemblyProduct("Kimi Terminal")]
[assembly: AssemblyCompany("Kimi Terminal")]

namespace KimiSetup
{
    // The small dithered challenge stays a GIF. For the opaque clips,
    // KMA1 stores a little-endian frame count followed by (delay ms, byte
    // length, JPEG) records. Decode one frame at a time with Windows GDI+.
    sealed partial class MoviePlayer : IDisposable
    {
        readonly Image view;
        readonly DispatcherTimer clock = new DispatcherTimer();
        Stream stream;
        Gdi.Image gif;
        Gdi.Bitmap frame;
        WriteableBitmap surface;
        byte[] delays;
        BinaryReader sequence;
        byte[] scratch;
        int index, count;

        public MoviePlayer(Image target)
        {
            view = target;
            clock.Tick += delegate { Paint(); };
        }

        public void Play(int id)
        {
            Dispose();
            if (id == 0 || id == 1)
            {
                using (var picture = Wizard.Asset(id == 1 ? "dragon.jpg" : "surprise.jpg"))
                using (var cat = Gdi.Image.FromStream(picture)) Draw(cat);
                return;
            }
            string name = id == 5 ? "5.gif" : id + ".kma";
#if MAINTENANCE
            stream = id == 66 ? Wizard.Asset(name) :
                File.OpenRead(Path.Combine(AppDomain.CurrentDomain.BaseDirectory, name));
#else
            stream = Wizard.Asset(name);
#endif
            if (id == 5)
            {
                gif = Gdi.Image.FromStream(stream);
                count = gif.GetFrameCount(Imaging.FrameDimension.Time);
                delays = Array.IndexOf(gif.PropertyIdList, 0x5100) >= 0
                    ? gif.GetPropertyItem(0x5100).Value : new byte[0];
            }
            else
            {
                sequence = new BinaryReader(stream);
                if (sequence.ReadUInt32() != 0x31414D4B) throw new InvalidDataException("动图格式错误");
                count = sequence.ReadInt32();
                scratch = new byte[65536];
            }
            if (count < 2 || count > 1000) throw new InvalidDataException("动图帧不完整");
            index = 0;
            Paint();
            clock.Start();
        }

        void Paint()
        {
            int ms;
            if (gif != null)
            {
                gif.SelectActiveFrame(Imaging.FrameDimension.Time, index);
                Draw(gif);
                int ticks = delays.Length >= (index + 1) * 4 ? BitConverter.ToInt32(delays, index * 4) : 8;
                ms = Math.Max(2, ticks) * 10;
            }
            else
            {
                if (index == 0) stream.Position = 8;
                ms = sequence.ReadInt32();
                int length = sequence.ReadInt32();
                if (ms < 20 || ms > 10000 || length < 4 || length > scratch.Length)
                    throw new InvalidDataException("动图帧参数错误");
                int offset = 0;
                while (offset < length)
                {
                    int n = sequence.Read(scratch, offset, length - offset);
                    if (n == 0) throw new EndOfStreamException();
                    offset += n;
                }
                using (var buffer = new MemoryStream(scratch, 0, length, false))
                using (var image = Gdi.Image.FromStream(buffer))
                    Draw(image);
            }
            clock.Interval = TimeSpan.FromMilliseconds(ms);
            index = (index + 1) % count;
        }

        void Draw(Gdi.Image image)
        {
            if (frame == null)
            {
                frame = new Gdi.Bitmap(image.Width, image.Height, Imaging.PixelFormat.Format32bppPArgb);
                surface = new WriteableBitmap(image.Width, image.Height, 96, 96, PixelFormats.Pbgra32, null);
                double scale = Math.Min(244.0 / image.Width, 263.0 / image.Height);
                view.Width = image.Width * scale;
                view.Height = image.Height * scale;
                view.Source = surface;
            }
            if (frame.Width != image.Width || frame.Height != image.Height)
                throw new InvalidDataException("动图尺寸错误");
            using (var g = Gdi.Graphics.FromImage(frame))
            {
                g.Clear(Gdi.Color.Transparent);
                g.DrawImageUnscaled(image, 0, 0);
            }
            var region = new Gdi.Rectangle(0, 0, frame.Width, frame.Height);
            var data = frame.LockBits(region, Imaging.ImageLockMode.ReadOnly, frame.PixelFormat);
            try { surface.WritePixels(new Int32Rect(0, 0, frame.Width, frame.Height), data.Scan0,
                    data.Stride * frame.Height, data.Stride); }
            finally { frame.UnlockBits(data); }
        }

        public void Dispose()
        {
            clock.Stop();
            count = 0;
            view.Source = null;
            if (frame != null) frame.Dispose();
            if (gif != null) gif.Dispose();
            if (sequence != null) sequence.Dispose();
            else if (stream != null) stream.Dispose();
            frame = null;
            surface = null;
            gif = null;
            stream = null;
            sequence = null;
            scratch = null;
        }
    }

    sealed partial class Wizard
    {
        readonly Window window;
        readonly MoviePlayer player;
        readonly StackPanel choices;
        readonly TextBox folder;
        int result = 2;
        bool busy;
        string destination;
        readonly string mode;

        public static Stream Asset(string name)
        {
            var stream = Assembly.GetExecutingAssembly().GetManifestResourceStream(name);
            if (stream == null) throw new InvalidDataException("缺少安装资源 " + name);
            return stream;
        }

        T Get<T>(string name) where T : FrameworkElement
        {
            return (T)window.FindName(name);
        }

        Wizard(string operation, string path)
        {
            mode = operation;
            destination = path;
            window = (Window)Application.LoadComponent(new Uri("/Wizard.xaml", UriKind.Relative));
            double scale = Math.Min(1.0, Math.Min(SystemParameters.WorkArea.Width / window.Width,
                                                 SystemParameters.WorkArea.Height / window.Height));
            window.Width *= scale;
            window.Height *= scale;
            // The Win32 icon is already in the executable. WPF uses it by default.
            window.Title = mode == "install" ? "安装 Kimi Terminal" : "卸载 Kimi Terminal";
            Get<TextBlock>("Mode").Text = mode == "install" ? "安装向导" : "卸载向导";
            Get<TextBlock>("Version").Text = Build.Label + "   /   Windows x64";
            folder = Get<TextBox>("Folder");
            folder.Text = destination;
            choices = Get<StackPanel>("Choices");
            player = new MoviePlayer(Get<Image>("Movie"));
            Get<Grid>("TitleBar").MouseLeftButtonDown += delegate { window.DragMove(); };
            Get<Button>("Dismiss").Click += delegate { window.Close(); };
            Get<Button>("Browse").Click += delegate
            {
                using (var chooser = new Forms.FolderBrowserDialog())
                {
                    chooser.Description = "选择 Kimi Terminal 的安装目录";
                    chooser.SelectedPath = folder.Text;
                    if (chooser.ShowDialog() == Forms.DialogResult.OK)
                    {
                        string selected = chooser.SelectedPath;
                        folder.Text = String.Equals(Path.GetFileName(selected), "Kimi Terminal",
                            StringComparison.OrdinalIgnoreCase) ? selected : Path.Combine(selected, "Kimi Terminal");
                    }
                }
            };
            window.PreviewKeyDown += delegate(object sender, KeyEventArgs e)
            {
                if (e.Key == Key.Escape && !busy) { e.Handled = true; window.Close(); }
            };
            window.Closing += delegate(object sender, System.ComponentModel.CancelEventArgs e) { e.Cancel = busy; };
            window.Closed += delegate { player.Dispose(); };
        }

        void Page(int gif, string caption, string stage, string heading, string text, string hint)
        {
            choices.Children.Clear();
            Get<TextBlock>("Caption").Text = caption;
            Get<TextBlock>("Stage").Text = stage;
            Get<TextBlock>("Heading").Text = heading;
            Get<TextBlock>("Description").Text = text;
            Get<TextBlock>("Description").Visibility = String.IsNullOrEmpty(text) ? Visibility.Collapsed : Visibility.Visible;
            Get<TextBlock>("Hint").Text = hint;
            Get<TextBlock>("Hint").Visibility = String.IsNullOrEmpty(hint) ? Visibility.Collapsed : Visibility.Visible;
            Get<TextBlock>("Hint").ToolTip = hint;
            Get<StackPanel>("Agreement").Visibility = Visibility.Collapsed;
            Get<StackPanel>("Location").Visibility = Visibility.Collapsed;
            Get<Button>("Dismiss").Visibility = busy ? Visibility.Hidden : Visibility.Visible;
            Get<ProgressBar>("Progress").Visibility = busy ? Visibility.Visible : Visibility.Collapsed;
            Get<ProgressBar>("Progress").IsIndeterminate = busy;
            player.Play(gif);
            if (window.IsVisible && SystemParameters.ClientAreaAnimation)
            {
                Get<Grid>("Page").BeginAnimation(UIElement.OpacityProperty,
                    new DoubleAnimation(0.3, 1, TimeSpan.FromMilliseconds(165)));
                // Pop up the challenge. Let the farewell line appear just before the GIF.
                var portrait = Get<Grid>("Portrait");
                var scale = new ScaleTransform();
                var transform = new TransformGroup();
                transform.Children.Add(scale);
                transform.Children.Add(new RotateTransform(-3));
                portrait.RenderTransform = transform;
                var rise = new DoubleAnimation(gif == 5 ? 0.78 : 0.95, 1, TimeSpan.FromMilliseconds(260));
                rise.EasingFunction = new BackEase { Amplitude = 0.45, EasingMode = EasingMode.EaseOut };
                scale.BeginAnimation(ScaleTransform.ScaleXProperty, rise);
                scale.BeginAnimation(ScaleTransform.ScaleYProperty, rise);
                var fade = new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(160));
                fade.BeginTime = TimeSpan.FromMilliseconds(gif == 4 ? 280 : 0);
                portrait.Opacity = 0;
                portrait.BeginAnimation(UIElement.OpacityProperty, fade);
            }
        }

        Button Choice(string id, string label, bool primary, Action click)
        {
            var button = new Button { Content = label, MinWidth = 112, Margin = new Thickness(10, 0, 0, 0) };
            AutomationProperties.SetAutomationId(button, id);
            AutomationProperties.SetName(button, label);
            if (primary) button.Style = (Style)window.FindResource("Action");
            button.Click += delegate { if (!busy && button.IsEnabled && choices.Children.Contains(button)) click(); };
            choices.Children.Add(button);
            return button;
        }

        void Finish(int code)
        {
            result = code;
            window.Close();
        }

        void Terms()
        {
            Page(1, "哈气龙 · 签个爪印再走", "01   本耄哈气协议", "先和本耄约法三章", "", "");
            Get<StackPanel>("Agreement").Visibility = Visibility.Visible;
            Choice("Cancel", "取消", false, delegate { Finish(2); });
            var next = Choice("TermsNext", "下一步", true, Start);
            next.SetBinding(UIElement.IsEnabledProperty, new System.Windows.Data.Binding("IsChecked")
                { Source = Get<CheckBox>("AcceptTerms"), Mode = System.Windows.Data.BindingMode.OneWay });
        }

        void Start()
        {
            if (Get<CheckBox>("AcceptTerms").IsChecked != true) { Terms(); return; }
            if (destination.Length == 0)
            {
                destination = DefaultPath();
                folder.Text = destination;
            }
            Page(3, "本耄亲自监工", "02   安装位置", "给本耄选个窝",
                "本耄和配置住一块儿，谁也别想把咱俩分开。\n装好后本耄就蹲在你桌面上，双击就行，别乱摸。",
                "请选择当前账户可写入的文件夹。");
            Get<StackPanel>("Location").Visibility = Visibility.Visible;
            Choice("BackToTerms", "上一步", false, Terms);
            Choice("Next", "下一步", true, Confirm);
        }

        void Confirm()
        {
            try
            {
                string path = folder.Text.Trim();
                if (path.Length < 4 || path[1] != ':' || path[2] != '\\' || path.IndexOf('"') >= 0)
                    throw new ArgumentException();
                destination = Path.GetFullPath(path).TrimEnd('\\');
                if (destination.Length < 4 || destination.Length > 220 || File.Exists(destination)
                    || !Directory.Exists(Path.GetPathRoot(destination))) throw new ArgumentException();
            }
            catch (Exception)
            {
                Get<TextBlock>("Hint").Text = "请输入有效的本地文件夹路径，例如 D:\\Kimi Terminal。";
                folder.Focus();
                return;
            }
            Page(5, "哈气警告！", "03   确认安装", "什么身份就敢安装本耄？",
                "有胆就点「直面哈气」，让本耄住进去。\n\n" +
                "手抖了？点「怕了怕了」退出去，\n本耄保证不笑你。……噗。", destination);
            Choice("Retreat", "怕了怕了", false, Retreat);
            Choice("Install", "直面哈气", true, Install);
        }

        void Retreat()
        {
            Page(4, "本耄先走一步", "已取消安装", "怕了那就退下吧",
                "安装尚未开始，原来的文件都还在。", "");
            Choice("CloseResult", "关闭", true, delegate { Finish(2); });
        }

        void Installing()
        {
            busy = true;
            Page(3, "本耄亲自监工", "正在安装", "马上就好啦", "正在安装 Kimi Terminal 并创建桌面快捷方式。", destination);
        }

        async void Install()
        {
            if (Get<CheckBox>("AcceptTerms").IsChecked != true) { Terms(); return; }
            Installing();
            try
            {
                int code = await Task.Run(() => InstallPackage(destination));
                if (code != 0 || !File.Exists(Path.Combine(destination, "Kimi Terminal.exe")))
                    throw new IOException("安装程序返回 " + code + "，请检查安装目录和磁盘空间。");
                Installed();
            }
            catch (Exception ex)
            {
                busy = false;
                result = 1;
                Page(3, "稍等一下", "安装中断", "暂时无法完成安装", ex.Message, destination);
                Choice("CloseResult", "关闭", false, delegate { Finish(1); });
                Choice("Retry", "重新选择目录", true, Start);
            }
        }

        void Installed()
        {
            busy = false;
            result = 0;
            Page(6, "本耄就位", "安装完成", "欢迎使用 Kimi Terminal",
                "桌面快捷方式已创建。下次见面，双击它就好。", destination);
            Choice("Done", "完成", false, delegate { Finish(0); });
            Choice("Open", "立即打开", true, delegate
            {
                try
                {
                    Process.Start(new ProcessStartInfo(Path.Combine(destination, "Kimi Terminal.exe"))
                        { WorkingDirectory = destination, UseShellExecute = false });
                    Finish(0);
                }
                catch (Exception ex) { Get<TextBlock>("Hint").Text = ex.Message; }
            });
        }

        void Remove()
        {
            Page(5, "哈气警告！", "确认卸载", "什么身份敢卸载本耄？",
                "「早看你不顺眼了」？巧了，本耄也是！\n\n" +
                "真卸载的话，本地会话、保存的密码、\n配置、日志和自动备份可就全没了。\n\n" +
                "舍不得就点「继续直面哈气」，本耄当无事发生。",
                "本耄只提醒一次：删除后无法恢复，请先备份！");
            Choice("Remove", "早看你不顺眼了", false, BeginRemoval);
            Choice("Keep", "继续直面哈气", true, Kept);
        }

        void Kept()
        {
            result = 2;
            Page(66, "本耄勉强原谅你", "已取消卸载", "还敢继续直面本耄？算你识相！",
                "哟哟哟，刚才那股狠劲儿呢？\n\n" +
                "本耄才往前走了两步，你就怂了？\n\n" +
                "行，给你留点面子，就当是鼠标自己点的。\n\n" +
                "桌面还是本耄的，你的会话和设置也都没动。", "");
            Choice("CloseResult", "关闭", true, delegate { Finish(2); });
        }

        void Packing()
        {
            busy = true;
            Page(0, "连猫窝也要搬走？", "正在卸载", "本耄在收拾小鱼干…",
                "正在移除程序和快捷方式。", "请稍候，本耄收拾好就走。");
            var progress = Get<ProgressBar>("Progress");
            progress.IsIndeterminate = false;
            progress.Value = 0;
            StepTo(20);
        }

        void StepTo(double target)
        {
            var bar = Get<ProgressBar>("Progress");
            if (SystemParameters.ClientAreaAnimation)
                bar.BeginAnimation(ProgressBar.ValueProperty,
                    new DoubleAnimation(bar.Value, target, TimeSpan.FromMilliseconds(180)));
            else bar.Value = target;
        }

        // A private per-run directory links this window to Inno. No process
        // restart, global topmost flag or hard-coded completion timer.
        static string StageFile(string name)
        {
            return Path.Combine(AppDomain.CurrentDomain.BaseDirectory, name);
        }

        Process engine;
        readonly DispatcherTimer stages = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(40) };
        readonly Stopwatch elapsed = new Stopwatch();
        int phase;

        void BeginRemoval()
        {
            Packing();
            // Let the first progress frame reach the compositor before allowing
            // the engine to remove files. Confirmation is explicitly opt-in.
            window.Dispatcher.BeginInvoke(DispatcherPriority.ContextIdle, new Action(delegate
            {
                try
                {
                    if (engine == null || engine.HasExited) throw new IOException("卸载程序已退出。");
                    using (File.Open(StageFile("confirmed"), FileMode.CreateNew, FileAccess.Write)) { }
                    elapsed.Start();
                    stages.Tick += ReadStage;
                    stages.Start();
                }
                catch (Exception ex) { Interrupted(ex.Message); }
            }));
        }

        void ReadStage(object sender, EventArgs args)
        {
            if (File.Exists(StageFile("in-use")))
            {
                Interrupted("请先退出 Kimi Terminal，再重新卸载。");
                return;
            }
            if (File.Exists(StageFile("incomplete")))
            {
                Interrupted("软件已移除，部分个人数据仍被占用。请检查安装目录。");
                return;
            }
            if (engine.HasExited || File.Exists(StageFile("aborted")))
            {
                Interrupted("卸载程序已退出，请检查安装目录。");
                return;
            }
            // Keep even a very fast uninstall readable. Stages advance only
            // after the corresponding engine notification has arrived.
            if (phase == 0 && File.Exists(StageFile("removing")))
            {
                StepTo(40);
                phase = 1;
            }
            if (phase < 2 && elapsed.ElapsedMilliseconds >= 310 &&
                (File.Exists(StageFile("profiles")) || File.Exists(StageFile("finished"))))
            {
                Get<TextBlock>("Description").Text = "正在清理会话、个人配置和日志。";
                StepTo(75);
                phase = 2;
            }
            if (phase == 2 && elapsed.ElapsedMilliseconds >= 620 && File.Exists(StageFile("finished")))
            {
                Get<TextBlock>("Description").Text = "猫窝收拾好了。";
                StepTo(100);
                phase = 3;
                elapsed.Restart();
            }
            if (phase == 3 && elapsed.ElapsedMilliseconds >= 210) Removed();
            else if (elapsed.Elapsed.TotalMinutes > 3)
                Interrupted("卸载向导未收到结果，请检查安装目录。");
        }

        void Interrupted(string message)
        {
            stages.Stop();
            busy = false;
            result = 1;
            Page(0, "爪子卡住了", "卸载提示", "没能全部收拾好", message, "");
            Choice("CloseResult", "关闭", true, delegate { Finish(1); });
        }

        void Removed()
        {
            stages.Stop();
            busy = false;
            result = 0;
            Page(4, "本耄下班了", "卸载完成", "伤心，本耄不想再看到你了",
                "已卸载软件，并移除桌面快捷方式和个人配置。", "");
            Choice("CloseResult", "关闭", true, delegate { Finish(0); }).Focus();
        }

        int Run(FirstPaint cover, Process parent)
        {
            engine = parent;
            if (mode == "remove") Remove();
            else Terms();
            window.ContentRendered += delegate { cover.Dispose(); };
            window.ShowDialog();
            return result;
        }

        static string DefaultPath()
        {
            const string key = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\KimiTerminalNativeBeta_is1";
            using (var old = Registry.CurrentUser.OpenSubKey(key))
            {
                string path = old == null ? null : old.GetValue("InstallLocation") as string;
                if (!String.IsNullOrEmpty(path) && Directory.Exists(path)) return path.TrimEnd('\\');
            }
            foreach (var drive in DriveInfo.GetDrives())
                if (drive.DriveType == DriveType.Fixed && drive.IsReady && drive.Name[0] >= 'D')
                    return Path.Combine(drive.Name, "Kimi Terminal");
            return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                                "Programs", "Kimi Terminal");
        }

        // Run the same Inno engine for interactive and unattended installs.
        static int InstallPackage(string path)
        {
            string dir = Path.Combine(Path.GetTempPath(), "Kimi-" + Guid.NewGuid().ToString("N"));
            Directory.CreateDirectory(dir);
            string exe = Path.Combine(dir, "Setup.exe");
            try
            {
                // The engine installs these same two clips for offline uninstall.
                // Neither the engine nor Farewell.exe embeds a second copy.
                foreach (string name in new[] { "4.kma", "5.gif", "Engine.exe" })
                {
                    string file = name == "Engine.exe" ? exe : Path.Combine(dir, name);
                    using (var binary = Asset(name))
                    using (var output = new FileStream(file, FileMode.CreateNew, FileAccess.Write))
                        binary.CopyTo(output);
                }
                string args = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=\"" + path + "\"";
                using (var engine = Process.Start(new ProcessStartInfo(exe, args)
                       { WorkingDirectory = dir, UseShellExecute = false }))
                {
                    engine.WaitForExit();
                    return engine.ExitCode;
                }
            }
            finally
            {
                try
                {
                    File.Delete(exe);
                    File.Delete(Path.Combine(dir, "4.kma"));
                    File.Delete(Path.Combine(dir, "5.gif"));
                    Directory.Delete(dir);
                }
                catch (IOException) { }
                catch (UnauthorizedAccessException) { }
            }
        }

        [System.Runtime.CompilerServices.MethodImpl(System.Runtime.CompilerServices.MethodImplOptions.NoInlining)]
        internal static int RunInteractive(string[] args, FirstPaint cover)
        {
#if MAINTENANCE
            int pid;
            if (args.Length != 2 || args[0] != "remove" || !Int32.TryParse(args[1], out pid)) return 2;
            using (var parent = Process.GetProcessById(pid))
            {
                string ready = StageFile("wizard.pid");
                File.WriteAllText(ready + ".tmp", Process.GetCurrentProcess().Id.ToString(), System.Text.Encoding.ASCII);
                File.Move(ready + ".tmp", ready);
                return new Wizard("remove", "").Run(cover, parent);
            }
#else
            return new Wizard("install", RequestedPath(args)).Run(cover, null);
#endif
        }

        static string RequestedPath(string[] args)
        {
            foreach (var arg in args)
                if (arg.StartsWith("/DIR=", StringComparison.OrdinalIgnoreCase))
                    return Path.GetFullPath(arg.Substring(5)).TrimEnd('\\');
            return "";
        }

        internal static int Silent(string[] args)
        {
#if MAINTENANCE
            return 2;
#else
            if (!Array.Exists(args, s => s.Equals("/ACCEPTTERMS", StringComparison.OrdinalIgnoreCase))) return 2;
            string path = RequestedPath(args);
            if (path.Length == 0) path = DefaultPath();
            return path.Length < 4 ? 1 : InstallPackage(path);
#endif
        }
    }

    static class Startup
    {
        [STAThread]
        public static int Main(string[] args)
        {
            bool silent = Array.Exists(args, s => s.Equals("/VERYSILENT", StringComparison.OrdinalIgnoreCase)
                || s.Equals("/SILENT", StringComparison.OrdinalIgnoreCase));
            try
            {
                if (silent) return Wizard.Silent(args);
#if MAINTENANCE
                const bool removing = true;
#else
                const bool removing = false;
#endif
                using (var cover = FirstPaint.Show(removing))
                    return Wizard.RunInteractive(args, cover);
            }
            catch (Exception ex)
            {
                if (!silent) ShowError(ex.Message);
                return 1;
            }
        }

        [System.Runtime.CompilerServices.MethodImpl(System.Runtime.CompilerServices.MethodImplOptions.NoInlining)]
        static void ShowError(string message)
        {
            MessageBox.Show(message, "Kimi Terminal", MessageBoxButton.OK, MessageBoxImage.Error);
        }
    }
}
