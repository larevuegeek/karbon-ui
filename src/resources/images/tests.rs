//! `ImageLoader` de bout en bout dans le harnais headless : la vue demande, le runtime
//! lance les tâches et livre les images sans passer par l'application.
use super::ImageLoader;
use crate::platform::headless::HeadlessApp;
use crate::resources::{ImageDecoder, ImageLoadOptions};
use crate::ui::{prelude::*, scene::Image, template::ImageSlot};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Décodeur de test : une image 3 × 3 dont le premier octet est la longueur des données.
struct Fake;
impl ImageDecoder for Fake {
    fn decode(&self, bytes: &[u8], _: ImageLoadOptions) -> crate::Result<Image> {
        Image::new(3, 3, [bytes.len() as u8, 0, 0, 255].repeat(9))
    }
}

/// `data:` de trois octets (`AAEC`), une autre de six, et un fichier absent.
const THREE: &str = "data:image/png;base64,AAEC";
const SIX: &str = "data:image/png;base64,AAECAwQF";
const MISSING: &str = "nowhere/cover.jpg";

struct Gallery {
    images: ImageLoader,
    slots: RefCell<Vec<ImageSlot>>,
    seen: Cell<Option<bool>>,
    builds: Cell<u32>,
    app_tasks: Cell<u32>,
}
impl Application for Gallery {
    type Message = ();
    fn view(&self, _: &ViewContext) -> Element {
        self.builds.set(self.builds.get() + 1);
        let mut slots = self.slots.borrow_mut();
        slots.clear();
        slots.push(self.images.load(THREE));
        slots.push(self.images.load_sized(MISSING, 64));
        self.seen.set(Some(self.images.get(SIX).is_some()));
        column("page", [])
    }
    fn update(&mut self, _: ()) -> bool {
        false
    }
    fn task_completed(&mut self, _: crate::task::TaskResult) -> bool {
        self.app_tasks.set(self.app_tasks.get() + 1);
        false
    }
    fn image_loader(&self) -> Option<ImageLoader> {
        Some(self.images.clone())
    }
}

#[test]
fn images_load_in_the_background_without_the_application() -> crate::Result<()> {
    let resolved = Arc::new(Mutex::new(Vec::new()));
    let log = resolved.clone();
    let images = ImageLoader::new(Some(Arc::new(Fake)))
        .thumbnail_edge(32)
        .resolve(move |source, edge| {
            log.lock().unwrap().push((source.to_string(), edge));
            PathBuf::from(source)
        });
    let mut app = HeadlessApp::new(Gallery {
        images: images.clone(),
        slots: RefCell::new(Vec::new()),
        seen: Cell::new(None),
        builds: Cell::new(0),
        app_tasks: Cell::new(0),
    })?;
    {
        let gallery = app.app();
        // Premier tour : l'image d'attente transparente, rien en cache.
        assert_eq!(gallery.slots.borrow()[0].image().unwrap().width, 1);
        assert_eq!(gallery.seen.get(), Some(false));
    }
    let builds = app.app().builds.get();
    app.run_tasks()?;
    let gallery = app.app();
    // La source a reçu son image ; `get` a fait reconstruire la vue, qui la trouve.
    let first = gallery.slots.borrow()[0].image().unwrap();
    assert_eq!((first.width, first.pixels[0]), (3, 3));
    assert_eq!(gallery.seen.get(), Some(true));
    assert!(gallery.builds.get() > builds);
    // Le fichier absent garde son image d'attente ; `resolve` a vu sa taille.
    assert_eq!(gallery.slots.borrow()[1].image().unwrap().width, 1);
    assert!(
        resolved
            .lock()
            .unwrap()
            .contains(&(MISSING.to_string(), 64))
    );
    // Les adresses `data:` ne passent pas par `resolve`, et l'application n'a rien reçu.
    assert!(
        resolved
            .lock()
            .unwrap()
            .iter()
            .all(|(s, _)| !s.starts_with("data:"))
    );
    assert_eq!(gallery.app_tasks.get(), 0);
    assert_eq!(images.peek(SIX).unwrap().pixels[0], 6);
    Ok(())
}

#[test]
fn cancelled_decodes_are_requested_again() {
    let images = ImageLoader::new(Some(Arc::new(Fake))).max_in_flight(1);
    images.preload([THREE, SIX]);
    // Une seule tâche à la fois : la seconde attend.
    assert_eq!(images.take_commands().len(), 1);
    assert!(images.take_commands().is_empty());
    // L'application annule tout : la tâche en vol est redemandée.
    images.cancelled_all();
    assert_eq!(images.take_commands().len(), 1);
}

#[test]
fn a_loader_without_decoder_shows_its_placeholder() {
    let placeholder = Arc::new(Image::new(2, 2, vec![0; 16]).unwrap());
    let images = ImageLoader::new(None).placeholder(placeholder);
    assert_eq!(images.load(THREE).image().unwrap().width, 2);
    assert!(images.take_commands().is_empty());
    assert!(images.load("").image().is_some());
}

const NINE: &str = "data:image/png;base64,AAECAwQFBgcI";

/// Exécute ces tâches du chargeur sur ce thread et lui livre leurs résultats.
fn run(images: &ImageLoader, commands: Vec<crate::task::TaskCommand>) {
    for command in commands {
        if let crate::task::TaskCommand::Spawn(task) = command {
            images.completed(task.run_now());
        }
    }
}

const TWELVE: &str = "data:image/png;base64,AAECAwQFBgcICQoL";
const FIFTEEN: &str = "data:image/png;base64,AAECAwQFBgcICQoLDA0O";

#[test]
fn the_oldest_then_the_latest_requests_go_first_and_hidden_sources_are_forgotten() {
    let images = ImageLoader::new(Some(Arc::new(Fake))).max_in_flight(2);
    let _busy = (images.load(THREE), images.load(SIX));
    let first = images.take_commands();
    // Deux places, occupées : NINE et TWELVE attendent, puis la vue défile (FIFTEEN).
    let _nine = images.load(NINE);
    let twelve = images.load(TWELVE);
    assert!(images.take_commands().is_empty());
    let _fifteen = images.load(FIFTEEN);
    run(&images, first);
    // La plus ancienne (NINE), puis celle du dernier tour (FIFTEEN) ; TWELVE attend.
    let next = images.take_commands();
    run(&images, next);
    let peeked: Vec<bool> = [NINE, TWELVE, FIFTEEN]
        .map(|s| images.peek(s).is_some())
        .into();
    assert_eq!(peeked, [true, false, true]);
    // La carte de TWELVE sort de la vue : sa demande est oubliée.
    drop(twelve);
    assert!(images.take_commands().is_empty());
}

#[test]
fn a_full_task_queue_keeps_the_request_waiting() {
    let images = ImageLoader::new(Some(Arc::new(Fake)));
    let slot = images.load(THREE);
    let mut commands = images.take_commands();
    let Some(crate::task::TaskCommand::Spawn(task)) = commands.pop() else {
        panic!("tâche attendue");
    };
    let full = crate::task::TaskResult::failure(task.id, crate::task::TaskError::QueueFull);
    assert!(!images.completed(full));
    // Pas une image cassée : redemandée, puis livrée à la source.
    let again = images.take_commands();
    assert_eq!(again.len(), 1);
    run(&images, again);
    assert_eq!(slot.image().unwrap().width, 3);
}

#[test]
fn an_image_still_shown_survives_eviction_without_a_new_decode() {
    // Budget d'une seule image 3 × 3 : la seconde chasse la première du cache.
    let images = ImageLoader::new(Some(Arc::new(Fake))).budget(36);
    let three = images.load(THREE);
    let six = images.load(SIX);
    let commands = images.take_commands();
    run(&images, commands);
    let shown = three.image().unwrap();
    // THREE, toujours affichée, revient telle quelle : même image, rien à décoder.
    let again = images.peek(THREE).unwrap();
    assert!(Arc::ptr_eq(&again, &shown));
    assert!(
        images
            .load(THREE)
            .image()
            .is_some_and(|i| Arc::ptr_eq(&i, &shown))
    );
    assert!(images.take_commands().is_empty());
    // Plus affichée nulle part, puis chassée par NINE : elle est vraiment perdue.
    drop((three, shown, again, six));
    let _nine = images.load(NINE);
    let commands = images.take_commands();
    run(&images, commands);
    assert!(images.peek(THREE).is_none());
}
