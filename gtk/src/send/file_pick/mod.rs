mod imp;

use adw::prelude::*;
use gtk::subclass::prelude::ObjectSubclassIsExt as _;
use gtk::{gdk, gio, glib};

glib::wrapper! {
    pub struct FilePickPage(ObjectSubclass<imp::FilePickPage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl FilePickPage {
    /// Builds the page, titled with the target device's name.
    pub fn new(device_name: &str) -> Self {
        let page: Self = glib::Object::builder().build();
        page.set_title(device_name);
        page
    }

    /// Registers `f` to run with the file the user picks (by drop or chooser).
    pub fn connect_file_chosen<F: Fn(gio::File) + 'static>(&self, f: F) {
        self.imp().on_file_chosen.replace(Some(Box::new(f)));
    }

    /// Opens the system file chooser, forwarding the picked file to the same
    /// handler as a drag-and-drop.
    fn open_file_dialog(&self) {
        let window = self.root().and_downcast::<gtk::Window>();
        let dialog = gtk::FileDialog::builder().title("Choose a File").build();
        dialog.open(
            window.as_ref(),
            gio::Cancellable::NONE,
            glib::clone!(
                #[weak(rename_to = this)]
                self,
                move |result| match result {
                    Ok(file) => this.file_chosen(&file),
                    Err(err) => {
                        // Dismissing the chooser is expected, not an error.
                        if !err.matches(gtk::DialogError::Dismissed) {
                            eprintln!("file chooser failed: {err}");
                        }
                    }
                }
            ),
        );
    }

    /// Installs a drop target accepting a single file. While a compatible drag
    /// hovers, GTK sets `:drop(active)` on the drop area, which the stylesheet
    /// uses to highlight it — no manual enter/leave tracking needed.
    fn setup_drop_target(&self) {
        let target = gtk::DropTarget::new(gio::File::static_type(), gdk::DragAction::COPY);
        target.connect_drop(glib::clone!(
            #[weak(rename_to = this)]
            self,
            #[upgrade_or]
            false,
            move |_, value, _, _| match value.get::<gio::File>() {
                Ok(file) => {
                    this.file_chosen(&file);
                    true
                }
                Err(_) => false,
            }
        ));

        self.imp().drop_area.add_controller(target);
        ensure_dnd_css();
    }

    /// Forwards the chosen file to the registered handler, which moves the flow
    /// on to the transfer page.
    fn file_chosen(&self, file: &gio::File) {
        if let Some(callback) = self.imp().on_file_chosen.borrow().as_ref() {
            callback(file.clone());
        }
    }
}

/// Installs the style that highlights the drop zone while a drag hovers over
/// it, once for the whole process. GTK toggles the `:drop(active)` state; this
/// only supplies its (otherwise undefined) appearance for our status page.
fn ensure_dnd_css() {
    use std::sync::Once;

    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let Some(display) = gdk::Display::default() else {
            return;
        };
        let provider = gtk::CssProvider::new();
        provider.load_from_data(
            ".drop-zone:drop(active) {
                 background-color: alpha(@accent_bg_color, 0.1);
                 border-radius: 12px;
                 box-shadow: inset 0 0 0 2px @accent_color;
             }",
        );
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    });
}
