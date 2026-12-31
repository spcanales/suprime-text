//! AppKit builds its text menu from an NSTextView. Give it just the selected
//! plain text, keeping the editor in charge of the clipboard and undo history.
use crate::window::Command;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSMenu, NSMenuItem, NSTextView, NSView};
use objc2_foundation::{ns_string, MainThreadMarker, NSLocale, NSPoint, NSRange, NSRect, NSSize, NSString};
use std::cell::Cell;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

#[derive(Default)]
struct State {
    command: Cell<Option<Command>>,
    changed: Cell<bool>,
}

define_class!(
    // SAFETY: This is a main-thread-only NSTextView subclass. The action
    // signatures match AppKit, and no Rust editor references cross into Cocoa.
    #[unsafe(super = NSTextView)]
    #[thread_kind = MainThreadOnly]
    #[ivars = State]
    struct SuprimeSelectionView;

    impl SuprimeSelectionView {
        #[unsafe(method(cut:))]
        fn cut_text(&self, _: Option<&AnyObject>) {
            self.ivars().command.set(Some(Command::Cut));
        }

        #[unsafe(method(copy:))]
        fn copy_text(&self, _: Option<&AnyObject>) {
            self.ivars().command.set(Some(Command::Copy));
        }

        #[unsafe(method(paste:))]
        fn paste_text(&self, _: Option<&AnyObject>) {
            self.ivars().command.set(Some(Command::Paste));
        }

        #[unsafe(method(editorAction:))]
        fn editor_action(&self, item: &NSMenuItem) {
            if let Some((cmd, _, _)) = EXTRA.get(item.tag() as usize) {
                self.ivars().command.set(Some(*cmd));
            }
        }

        #[unsafe(method(didChangeText))]
        fn did_change_text(&self) {
            // SAFETY: invoke NSTextView's implementation of this same method.
            unsafe { let _: () = msg_send![super(self), didChangeText]; }
            self.ivars().changed.set(true);
        }
    }
);

const EXTRA: [(Command, &str, &str); 4] = [
    (Command::SelectAll, "Seleccionar todo", "Select All"),
    (Command::ZoomIn, "Aumentar tamaño", "Larger"),
    (Command::ZoomOut, "Reducir tamaño", "Smaller"),
    (Command::ZoomReset, "Tamaño original", "Actual Size"),
];

fn customize(menu: &NSMenu, view: &SuprimeSelectionView) {
    let spanish =
        NSLocale::preferredLanguages().firstObject().is_some_and(|lang| lang.hasPrefix(ns_string!("es")));
    let add = |menu: &NSMenu, index: usize| {
        let (_, es, en) = EXTRA[index];
        let title = NSString::from_str(if spanish { es } else { en });
        // SAFETY: editorAction: is defined above. The view lives through menu tracking.
        unsafe {
            let item =
                menu.addItemWithTitle_action_keyEquivalent(&title, Some(sel!(editorAction:)), ns_string!(""));
            item.setTag(index as isize);
            item.setTarget(Some(view));
        }
    };
    // A plain-text document cannot store rich-text attributes. Make the Font
    // submenu adjust the real editor instead of styling the temporary view.
    for i in 0..menu.numberOfItems() {
        let Some(sub) = menu.itemAtIndex(i).and_then(|item| item.submenu()) else { continue };
        if (0..sub.numberOfItems())
            .any(|j| sub.itemAtIndex(j).and_then(|item| item.action()) == Some(sel!(orderFrontFontPanel:)))
        {
            sub.removeAllItems();
            for index in 1..EXTRA.len() {
                add(&sub, index);
            }
            break;
        }
    }
    menu.addItem(&NSMenuItem::separatorItem(view.mtm()));
    add(menu, 0);
}

pub struct TextMenu(Retained<SuprimeSelectionView>);

impl Drop for TextMenu {
    fn drop(&mut self) {
        self.0.removeFromSuperview();
    }
}

impl TextMenu {
    pub fn show(window: &Window, text: &str, editable: bool) -> Option<Self> {
        let mtm = MainThreadMarker::new()?;
        let handle = window.window_handle().ok()?;
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else { return None };
        // SAFETY: winit lends us its NSView for the lifetime of the window, on the main thread.
        let parent = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
        let host = parent.window()?;
        let event = NSApplication::sharedApplication(mtm).currentEvent()?;
        let point = parent.convertPoint_fromView(event.locationInWindow(), None);
        // Position the first glyph at the click, so AppKit anchors lookups there.
        let frame = NSRect::new(NSPoint::new(point.x - 6., point.y - 6.), NSSize::new(360., 80.));
        let view = SuprimeSelectionView::alloc(mtm).set_ivars(State::default());
        // SAFETY: designated frame initializer on our allocated NSTextView subclass.
        let view: Retained<SuprimeSelectionView> = unsafe { msg_send![super(view), initWithFrame: frame] };
        view.setRichText(false);
        view.setEditable(editable);
        view.setSelectable(true);
        view.setAlphaValue(0.);
        let string = NSString::from_str(text);
        view.setString(&string);
        view.setSelectedRange(NSRange::new(0, string.length()));
        view.ivars().changed.set(false);
        let previous = host.firstResponder();
        parent.addSubview(&view);
        let session = Self(view);
        let view = &session.0;
        if !host.makeFirstResponder(Some(view)) {
            return None;
        }
        let menu = view.menuForEvent(&event);
        if let Some(menu) = &menu {
            customize(menu, view);
            NSMenu::popUpContextMenu_withEvent_forView(menu, &event, view);
        }
        host.makeFirstResponder(previous.as_deref());
        // A transparent NSTextView still intercepts clicks. Keep it only as
        // a target for delayed services, out of hit testing and accessibility.
        view.setHidden(true);
        menu.map(|_| session)
    }

    pub fn command(&self) -> Option<Command> {
        self.0.ivars().command.take()
    }

    // Services can finish after the menu has closed.
    pub fn replacement(&self) -> Option<String> {
        self.0.ivars().changed.take().then(|| self.0.string().to_string())
    }
}
