// CI-only entry point. Render the same XAML and controls to PNG without desktop capture.
using System;
using System.IO;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Controls;

namespace KimiSetup
{
    sealed partial class Wizard
    {
        void Snapshot(string name, string expectedCopy = null)
        {
            Get<Grid>("Page").BeginAnimation(UIElement.OpacityProperty, null);
            var portrait = Get<Grid>("Portrait");
            portrait.BeginAnimation(UIElement.OpacityProperty, null);
            portrait.Opacity = 1;
            portrait.RenderTransform = new RotateTransform(-3);
            window.UpdateLayout();
            var page = Get<Grid>("Page");
            var body = Get<StackPanel>("PageBody");
            if (body.ActualHeight > page.RowDefinitions[1].ActualHeight + 1)
                throw new InvalidDataException(name + ": wizard text overlaps the buttons");
            if (expectedCopy != null)
            {
                var description = Get<TextBlock>("Description");
                if (!description.IsVisible || description.Text.Replace("\r", "").Replace("\n", "") != expectedCopy)
                    throw new InvalidDataException(name + ": expected wizard copy is missing or changed");
            }
            var content = Get<FrameworkElement>("Paper");
            var target = new RenderTargetBitmap(808, 496, 96, 96, PixelFormats.Pbgra32);
            target.Render(content);
            var encoder = new PngBitmapEncoder();
            encoder.Frames.Add(BitmapFrame.Create(target));
            using (Stream output = File.Create(Path.Combine("target", "previews", name + ".png")))
                encoder.Save(output);
            player.VerifyFrames();
        }

        internal static void Preview()
        {
            Directory.CreateDirectory("target/previews");
            var wizard = new Wizard("install", @"C:\Kimi Terminal");
            wizard.Terms();
            wizard.window.Show();
            wizard.Snapshot("00-terms");
            var terms = wizard.Get<CheckBox>("AcceptTerms");
            var next = (Button)wizard.choices.Children[1];
            if (terms.IsChecked != false || next.IsEnabled) throw new InvalidDataException("Terms must default to off");
            terms.IsChecked = true;
            if (!next.IsEnabled) throw new InvalidDataException("Accepting terms did not unlock Next");
            terms.IsChecked = false;
            if (next.IsEnabled) throw new InvalidDataException("Unchecked agreement must block Next");
            terms.IsChecked = true;
            wizard.Start();
            wizard.Snapshot("01-folder",
                "本耄和配置住一块儿，谁也别想把咱俩分开。装好后本耄就蹲在你桌面上，双击就行，别乱摸。");
            wizard.folder.Text = "";
            wizard.Confirm();
            if (!wizard.folder.IsVisible || !wizard.Get<TextBlock>("Hint").Text.Contains("本地文件夹"))
                throw new InvalidDataException("Invalid folder must block installation and explain how to retry");
            wizard.folder.Text = wizard.destination;
            wizard.Confirm();
            wizard.Snapshot("02-install",
                "有胆就点「直面哈气」，让本耄住进去。" +
                "手抖了？点「怕了怕了」退出去，本耄保证不笑你。……噗。");
            wizard.Retreat();
            wizard.Snapshot("03-retreat");
            wizard.Installing();
            wizard.Snapshot("03-installing");
            wizard.Installed();
            wizard.Snapshot("04-complete");
            wizard.window.Close();
            var remover = new Wizard("remove", "");
            remover.Remove();
            remover.window.Show();
            remover.Snapshot("05-remove",
                "「早看你不顺眼了」？巧了，本耄也是！" +
                "真卸载的话，本地会话、保存的密码、配置、日志和自动备份可就全没了。" +
                "舍不得就点「继续直面哈气」，本耄当无事发生。");
            var hint = remover.Get<TextBlock>("Hint");
            if (!hint.IsVisible || hint.Text != "本耄只提醒一次：删除后无法恢复，请先备份！")
                throw new InvalidDataException("Missing uninstall backup warning");
            remover.Kept();
            remover.player.SeekPreview(60);
            remover.Snapshot("06-kept",
                "哟哟哟，刚才那股狠劲儿呢？" +
                "本耄才往前走了两步，你就怂了？" +
                "行，给你留点面子，就当是鼠标自己点的。" +
                "桌面还是本耄的，你的会话和设置也都没动。");
            remover.Packing();
            var progress = remover.Get<ProgressBar>("Progress");
            progress.BeginAnimation(ProgressBar.ValueProperty, null);
            progress.Value = 40;
            remover.Snapshot("07-progress");
            remover.Removed();
            remover.Snapshot("08-goodbye");
            remover.window.Close();
        }
    }

    sealed partial class MoviePlayer
    {
        internal void SeekPreview(int at)
        {
            for (int i = 0; i < at; i++) Paint();
        }

        internal void VerifyFrames()
        {
            if (count == 0 && surface != null) return; // Static reaction portrait.
            int stride = surface.PixelWidth * 4;
            byte[] first = new byte[stride * surface.PixelHeight];
            byte[] next = new byte[first.Length];
            surface.CopyPixels(first, stride, 0);
            bool changed = false;
            for (int i = 1; i < count; i++)
            {
                Paint();
                if (changed) continue;
                surface.CopyPixels(next, stride, 0);
                for (int j = 0; j < next.Length; j++)
                    if (first[j] != next[j]) { changed = true; break; }
            }
            if (!changed) throw new InvalidDataException("Animation has no motion");
            Paint(); // wrap around and decode the first frame again
            Console.WriteLine("Verified {0} frames and loop", count);
        }
    }

    static class PreviewTest
    {
        [STAThread]
        public static int Main()
        {
            try { Wizard.Preview(); return 0; }
            catch (Exception e) { Console.Error.WriteLine(e); return 1; }
        }
    }
}
