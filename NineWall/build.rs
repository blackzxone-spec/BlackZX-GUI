fn main() {
    for lib in [
        "gtk-3.so.0",
        "gobject-2.0.so.0",
        "glib-2.0.so.0",
        "gdk_pixbuf-2.0.so.0",
        "gdk-3.so.0",
        "cairo.so.2",
    ] {
        println!("cargo:rustc-link-arg-bin=ninewall=-l:lib{lib}");
    }
}
