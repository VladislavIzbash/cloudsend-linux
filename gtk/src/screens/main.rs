use gtk::prelude::GtkWindowExt as _;

pub fn main_window(app: &adw::Application) {
    let view_stack = adw::ViewStack::new();
    
    view_stack.add_titled_with_icon(&gtk::Label::builder().label("Receive").build(), None, "Receive", "document-save");
    view_stack.add_titled_with_icon(&gtk::Label::builder().label("Send").build(), None, "Send", "document-send");

    let toolbar_view = adw::ToolbarView::builder()
        .content(&view_stack)
        .build();
    toolbar_view.add_top_bar(
        &adw::HeaderBar::builder()
            .title_widget(
                &adw::ViewSwitcher::builder()
                    .stack(&view_stack)
                    .policy(adw::ViewSwitcherPolicy::Wide)
                    .build()
            )
            .build()      
    );

    adw::ApplicationWindow::builder()
        .application(app)
        .title("File Transfer")
        .content(&toolbar_view)
        .build()
        .present();
}