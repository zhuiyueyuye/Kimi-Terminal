use super::*;
pub(super) fn sync_editor_theme(main: &AppWindow, editor: &EditorWindow) {
    editor.set_dark_mode(main.get_dark_mode());
    editor.set_ui_scale(main.get_ui_scale());
    editor.set_ui_font_family(main.get_ui_font_family());
    editor.set_wallpaper_img(main.get_wallpaper_img());
    editor.set_wallpaper_blurred(main.get_wallpaper_blurred());
    editor.set_wallpaper_frost(main.get_wallpaper_frost());
    editor.set_wallpaper_active(main.get_wallpaper_active());
    editor.set_wallpaper_overlay(main.get_wallpaper_overlay());
    editor.set_opaque_popups(main.get_opaque_popups());
    editor.set_wp_accent(main.get_wp_accent());
    editor.set_wp_tint(main.get_wp_tint());
    editor.set_theme_palette_dark(main.get_theme_palette_dark());
    editor.set_theme_palette_light(main.get_theme_palette_light());
    editor.set_immersive_colors(main.get_immersive_colors());
}
