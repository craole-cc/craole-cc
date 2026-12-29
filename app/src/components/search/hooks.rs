use super::_prelude::*;

/// True while a keystroke belongs to something the visitor is typing into, so a
/// one-key shortcut never eats a character out of a field.
#[cfg(feature = "hydrate")]
fn is_typing(event : &KeyboardEvent,) -> bool {
  event
    .target()
    .and_then(|target| target.dyn_into::<HtmlElement>().ok(),)
    .is_some_and(|element| {
      element.is_content_editable()
        || matches!(element.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
    },)
}

pub fn use_spotlight_keyboard(set_open : WriteSignal<bool,>,) {
  #[cfg(feature = "hydrate")]
  Effect::new(move |_| {
    let handler = Closure::<dyn Fn(KeyboardEvent,),>::wrap(Box::new(move |e : KeyboardEvent| {
      if e.key() == "Escape" {
        set_open.set(false,);
        return;
      }
      // `/`, the way most of the web does search — not `Cmd/Ctrl+K`, which is a
      // browser and window-manager accelerator before it is ever ours: on a
      // tiling WM it is a layout command, and the browser keeps it for the
      // address bar. Taking a key away from the system to reach one panel is a
      // bad trade; `/` is the convention, and it costs a character only in
      // fields, which are guarded.
      if e.key() != "/" || is_typing(&e,) {
        return;
      }
      e.prevent_default();
      set_open.set(true,);
    },),);
    if let Some(win,) = window() {
      let cb = handler.as_ref().unchecked_ref::<js_sys::Function>().clone();
      let _ = win.add_event_listener_with_callback("keydown", &cb,);
    }
    handler.forget();
  },);
}

pub fn use_focus_on_open(
  open : ReadSignal<bool,>,
  set_query : WriteSignal<String,>,
  input_ref : NodeRef<LeptosInput,>,
) {
  Effect::new(move |_| {
    if !open.get() {
      return;
    }
    set_query.set(String::new(),);
    #[cfg(feature = "hydrate")]
    if let Some(win,) = window() {
      let cb = Closure::<dyn Fn(),>::wrap(Box::new(move || {
        if let Some(el,) = input_ref.get() {
          let _ = el.focus();
        }
      },),);
      let _ =
        win.set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 30,);
      cb.forget();
    }
  },);
}
