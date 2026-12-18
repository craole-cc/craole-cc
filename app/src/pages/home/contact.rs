use crate::prelude::*;

const CONTACT_NAME_KEY : &'static str = "craole:contact:name";
const CONTACT_EMAIL_KEY : &'static str = "craole:contact:email";
const CONTACT_SUBJECT_KEY : &'static str = "craole:contact:subject";
const CONTACT_MESSAGE_KEY : &'static str = "craole:contact:message";
const CONTACT_KEYS : [&'static str; 4] = [
  CONTACT_NAME_KEY,
  CONTACT_EMAIL_KEY,
  CONTACT_SUBJECT_KEY,
  CONTACT_MESSAGE_KEY,
];

#[cfg(feature = "hydrate")]
fn contact_stored(key : &'static str,) -> String {
  window()
    .and_then(|win| win.session_storage().ok().flatten())
    .and_then(|storage| storage.get_item(key,).ok().flatten())
    .unwrap_or_default()
}

#[cfg(not(feature = "hydrate"))]
fn contact_stored(_key : &'static str,) -> String {
  String::new()
}

#[cfg(feature = "hydrate")]
fn contact_store(key : &'static str, value : &str,) {
  if let Some(storage,) = window().and_then(|win| win.session_storage().ok().flatten(),) {
    let _ = storage.set_item(key, value,);
  }
}

#[cfg(not(feature = "hydrate"))]
fn contact_store(_key : &'static str, _value : &str,) {}

#[cfg(feature = "hydrate")]
fn contact_clear() {
  if let Some(storage,) = window().and_then(|win| win.session_storage().ok().flatten(),) {
    for key in CONTACT_KEYS {
      let _ = storage.remove_item(key,);
    }
  }
}

#[cfg(not(feature = "hydrate"))]
fn contact_clear() {}


#[component]
#[allow(clippy::too_many_lines)]
pub fn Contact() -> impl IntoView {
  let (name, set_name,) = signal(contact_stored(CONTACT_NAME_KEY,),);
  let (email, set_email,) = signal(contact_stored(CONTACT_EMAIL_KEY,),);
  let (subject, set_subject,) = signal(contact_stored(CONTACT_SUBJECT_KEY,),);
  let (message, set_message,) = signal(contact_stored(CONTACT_MESSAGE_KEY,),);
  let (website, set_website,) = signal(String::new(),);
  let (status, set_status,) = signal(Option::<String,>::None,);
  let (submitting, set_submitting,) = signal(false,);

  let submit = move |event : SubmitEvent| {
    event.prevent_default();
    if submitting.get() {
      return;
    }
    set_submitting.set(true,);
    set_status.set(None,);
    let name_value = name.get();
    let email_value = email.get();
    let subject_value = subject.get();
    let message_value = message.get();
    let website_value = website.get();

    spawn_local(async move {
      let result = submit_contact_message(
        name_value,
        email_value,
        subject_value,
        message_value,
        website_value,
      )
      .await;
      set_submitting.set(false,);
      match result {
        Ok((),) => {
          set_name.set(String::new(),);
          set_email.set(String::new(),);
          set_subject.set(String::new(),);
          set_message.set(String::new(),);
          contact_clear();
          set_status.set(Some("Thanks — your message is on its way. Expect a response from info@craole.cc soon.".into(),),);
        }
        Err(error,) => set_status.set(Some(error.to_string(),),),
      }
    },);
  };

  view! {
    <section id="contact" class="contact-section" aria-labelledby="contact-title">
      <div class="contact-section__inner readable">
        <div class="contact-section__intro">
          <div class="contact-section__copy">
            <p class="contact-section__label">"Have something to share?"</p>
            <h2 id="contact-title" class="contact-section__title">"Let's connect."</h2>
            <p class="contact-section__sub">
              "Whether you want to talk about a project, a photograph, a visual idea, music, teaching English, or a thought worth developing, I’d love to hear from you."
            </p>
          </div>
          <button
            class="contact-section__button"
            type="submit"
            form="contact-form"
            disabled=submitting
          >
            {move || if submitting.get() { "Sending…" } else { "Send message →" }}
          </button>
        </div>
        <form id="contact-form" class="contact-section__form" on:submit=submit>
          <div class="contact-section__fields">
            <label>
              "Name"
              <input
                required
                maxlength="120"
                autocomplete="name"
                prop:value=move || name.get()
                on:input=move |event| {
                  let value = event_target_value(&event);
                  contact_store(CONTACT_NAME_KEY, &value,);
                  set_name.set(value,);
                }
              />
            </label>
            <label>
              "Email"
              <input
                required
                type="email"
                maxlength="254"
                autocomplete="email"
                prop:value=move || email.get()
                on:input=move |event| {
                  let value = event_target_value(&event);
                  contact_store(CONTACT_EMAIL_KEY, &value,);
                  set_email.set(value,);
                }
              />
            </label>
          </div>
          <label>
            "Subject"
            <input
              required
              maxlength="180"
              prop:value=move || subject.get()
              on:input=move |event| {
                  let value = event_target_value(&event);
                  contact_store(CONTACT_SUBJECT_KEY, &value,);
                  set_subject.set(value,);
                }
            />
          </label>
          <label>
            "Message"
            <textarea
              required
              maxlength="8000"
              rows="6"
              prop:value=move || message.get()
              on:input=move |event| {
                  let value = event_target_value(&event);
                  contact_store(CONTACT_MESSAGE_KEY, &value,);
                  set_message.set(value,);
                }
            ></textarea>
          </label>
          // Honeypot field: invisible to normal visitors, useful against simple bots.
          <label class="contact-section__honeypot" aria-hidden="true">
            "Website"
            <input
              tabindex="-1"
              autocomplete="off"
              prop:value=move || website.get()
              on:input=move |event| set_website.set(event_target_value(&event))
            />
          </label>
          <p class="contact-section__note" aria-live="polite">
            {move || status.get().unwrap_or_else(|| "Expect a response from info@craole.cc soon.".into())}
          </p>
        </form>
      </div>
    </section>
  }
}
