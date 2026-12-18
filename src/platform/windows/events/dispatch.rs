//! Table de routage des messages Win32 vers leurs traitements (pointeur, clavier, texte,
//! zone non cliente, minuteries, peinture, fermeture).
use super::{
    super::{
        ffi::Hwnd,
        present::{self, paint, runtime},
        window::{change, timer, tray},
    },
    accessibility, keyboard, nonclient, pointer, send_ui, tasks, teardown, text,
};
use crate::ui::runtime::UiEvent;
use windows_sys::Win32::UI::{
    Controls::WM_MOUSELEAVE,
    WindowsAndMessaging::{
        DefWindowProcW, WM_ACTIVATE, WM_CAPTURECHANGED, WM_CHAR, WM_CONTEXTMENU, WM_DESTROY,
        WM_DPICHANGED, WM_DWMCOMPOSITIONCHANGED, WM_ENTERSIZEMOVE, WM_ERASEBKGND, WM_EXITSIZEMOVE,
        WM_GETMINMAXINFO, WM_GETOBJECT, WM_IME_CHAR, WM_IME_COMPOSITION, WM_IME_ENDCOMPOSITION,
        WM_IME_SETCONTEXT, WM_IME_STARTCOMPOSITION, WM_KEYDOWN, WM_KEYUP, WM_KILLFOCUS,
        WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCACTIVATE,
        WM_NCCALCSIZE, WM_NCHITTEST, WM_NCPAINT, WM_PAINT, WM_SETCURSOR, WM_SETFOCUS,
        WM_SETTINGCHANGE, WM_SIZE, WM_SIZING, WM_TIMER, WM_UNICHAR, WM_WINDOWPOSCHANGED,
    },
};

/// # Safety
/// Arguments d'un message reçu par `window_proc` : `lparam` peut désigner une structure
/// fournie par Windows (WM_DPICHANGED, WM_GETMINMAXINFO).
pub(super) unsafe fn window_message(
    window: Hwnd,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    if let Some(result) = accessibility::handle_message(window, message, wparam) {
        return result;
    }
    // Traitement Windows par défaut du message courant.
    // SAFETY : relais exact des arguments reçus de Windows pour cette même fenêtre,
    // pendant le traitement du message.
    let default_proc = || unsafe { DefWindowProcW(window, message, wparam, lparam) };
    // Le relâchement d'une touche garde son code de balayage pour `Application::key`
    // (`keyboard::key_up` ne reçoit pas lparam).
    if message == WM_KEYUP {
        super::scancode::remember_release(lparam);
    }
    match message {
        timer::FRAME_WAKE => {
            timer::frame_fired();
            // L'horloge est lue une fois la place de l'image prise dans la file de
            // présentation : intervalle constant entre lecture et affichage.
            runtime::prepare_pending_rebuild(window);
            runtime::wait_for_frame();
            runtime::hold_rebuild();
            send_ui(window, UiEvent::Timer(std::time::Instant::now()));
            0
        }
        tasks::TASK_WAKE => {
            tasks::deliver(window);
            0
        }
        tray::TRAY_MESSAGE => tray::message(window, wparam, lparam),
        // Explorateur redémarré : la zone de notification a perdu ses icônes.
        _ if message == tray::taskbar_created() => {
            tray::restore(window);
            default_proc()
        }
        WM_GETOBJECT => {
            accessibility::get_object(window, wparam, lparam).unwrap_or_else(default_proc)
        }
        WM_SETFOCUS => {
            send_ui(window, UiEvent::FocusChanged(true));
            0
        }
        WM_KILLFOCUS => {
            // Un geste au pointeur verrouillé finit, et le pointeur est rendu.
            super::pointer_lock::lost(window);
            send_ui(window, UiEvent::Cancel);
            send_ui(window, UiEvent::FocusChanged(false));
            text::reset();
            0
        }
        // Minuteries : caret, synchronisation UI Automation, puis réveil d'animation.
        WM_TIMER => {
            if text::is_timer(wparam) {
                send_ui(window, UiEvent::CaretTick);
                0
            } else if accessibility::timer_fired(window, wparam) {
                0
            } else if timer::fired(window, wparam) {
                send_ui(window, UiEvent::Timer(std::time::Instant::now()));
                0
            } else {
                default_proc()
            }
        }
        WM_CHAR => text::character_message(window, wparam, default_proc),
        WM_UNICHAR => text::unicode_character(window, wparam),
        // SAFETY : arguments du message courant, relayés par `set_context`.
        WM_IME_SETCONTEXT => unsafe { text::set_context(window, message, wparam, lparam) },
        WM_IME_STARTCOMPOSITION => text::start_composition(window, default_proc),
        WM_IME_COMPOSITION => text::composition(window, lparam, default_proc),
        WM_IME_ENDCOMPOSITION => text::end_composition(window, default_proc),
        WM_IME_CHAR => text::ime_character(default_proc),
        WM_SETCURSOR => pointer::set_cursor(lparam, default_proc),
        WM_CONTEXTMENU => pointer::context_menu(window, lparam, default_proc),
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            pointer::wheel(window, message, wparam, lparam, default_proc)
        }
        WM_MOUSEMOVE => pointer::mouse_move(window, lparam),
        WM_MOUSELEAVE => pointer::mouse_leave(window),
        WM_LBUTTONDOWN => pointer::button_down(window, lparam),
        WM_LBUTTONUP => pointer::button_up(window, lparam),
        // Boutons droit et du milieu, pour `on_pointer` ; Windows garde leur traitement.
        windows_sys::Win32::UI::WindowsAndMessaging::WM_RBUTTONDOWN => {
            let button = (crate::ui::runtime::PointerButton::Secondary, true);
            super::raw_input::side_button(window, lparam, button, default_proc)
        }
        windows_sys::Win32::UI::WindowsAndMessaging::WM_RBUTTONUP => {
            let button = (crate::ui::runtime::PointerButton::Secondary, false);
            super::raw_input::side_button(window, lparam, button, default_proc)
        }
        windows_sys::Win32::UI::WindowsAndMessaging::WM_MBUTTONDOWN => {
            let button = (crate::ui::runtime::PointerButton::Middle, true);
            super::raw_input::side_button(window, lparam, button, default_proc)
        }
        windows_sys::Win32::UI::WindowsAndMessaging::WM_MBUTTONUP => {
            let button = (crate::ui::runtime::PointerButton::Middle, false);
            super::raw_input::side_button(window, lparam, button, default_proc)
        }
        // Boutons 4 et 5 de la souris, pour `on_pointer` ; Windows garde leur traitement.
        windows_sys::Win32::UI::WindowsAndMessaging::WM_XBUTTONDOWN => {
            super::raw_input::extra_button(window, (wparam, lparam), true, default_proc)
        }
        windows_sys::Win32::UI::WindowsAndMessaging::WM_XBUTTONUP => {
            super::raw_input::extra_button(window, (wparam, lparam), false, default_proc)
        }
        // Le stylet : sa pression lue, puis les messages de souris de Windows (`pen.rs`).
        windows_sys::Win32::UI::WindowsAndMessaging::WM_POINTERDOWN
        | windows_sys::Win32::UI::WindowsAndMessaging::WM_POINTERUPDATE
        | windows_sys::Win32::UI::WindowsAndMessaging::WM_POINTERUP => {
            super::pen::pointer_message(wparam, default_proc)
        }
        WM_CAPTURECHANGED => pointer::capture_changed(window),
        WM_KEYDOWN => keyboard::key_down(window, wparam, lparam, default_proc),
        WM_KEYUP => keyboard::key_up(window, wparam, default_proc),
        // Touches tenues avec Alt, et F10, pour `Application::key` ; Windows garde leur
        // traitement (Alt+F4 ferme la fenêtre).
        windows_sys::Win32::UI::WindowsAndMessaging::WM_SYSKEYDOWN => {
            super::raw_input::system_key(window, (wparam, lparam), true, default_proc)
        }
        windows_sys::Win32::UI::WindowsAndMessaging::WM_SYSKEYUP => {
            super::raw_input::system_key(window, (wparam, lparam), false, default_proc)
        }
        // Alt seul ou F10 relâché : Windows ouvrirait le menu de la fenêtre (SC_KEYMENU sans
        // lettre), une boucle modale qui prend le clavier, alors que la fenêtre n'a pas de
        // barre de menus à montrer ; l'application garde la main (Alt+clic, Alt tenu pour
        // un geste). Alt+Espace (SC_KEYMENU avec l'espace) ouvre toujours ce menu, Alt+F4
        // ferme toujours la fenêtre.
        windows_sys::Win32::UI::WindowsAndMessaging::WM_SYSCOMMAND
            if super::raw_input::is_bare_key_menu(wparam, lparam) =>
        {
            0
        }
        WM_ERASEBKGND => 1, // Aucun effacement GDI opaque.
        WM_ENTERSIZEMOVE => nonclient::enter_size_move(window),
        WM_EXITSIZEMOVE => nonclient::exit_size_move(window),
        // SAFETY : pour WM_DPICHANGED, lparam pointe vers un RECT fourni par Windows.
        WM_DPICHANGED => unsafe { nonclient::dpi_changed(window, lparam) },
        WM_ACTIVATE => nonclient::activate(window, default_proc),
        WM_WINDOWPOSCHANGED => nonclient::position_changed(window, default_proc),
        WM_DWMCOMPOSITIONCHANGED => nonclient::composition_changed(window),
        // Réglages système (dont « Afficher les animations dans Windows »).
        WM_SETTINGCHANGE => {
            present::settings_changed(window);
            default_proc()
        }
        WM_SIZE => nonclient::size(window),
        // Toute la fenêtre reste une zone de contenu : aucun cadre à afficher,
        // même avec WS_THICKFRAME. Windows conserve le mécanisme de resize.
        WM_NCCALCSIZE => 0,
        // Notre bande et nos boutons remplacent le dessin du cadre système.
        WM_NCPAINT => 0,
        WM_NCACTIVATE => 1, // Autoriser l'activation sans repeindre ce cadre.
        // SAFETY : pour WM_SIZING, lparam pointe vers le RECT modifiable du geste.
        WM_SIZING if unsafe { change::sizing(window, wparam, lparam) } => 1,
        // SAFETY : pour WM_GETMINMAXINFO, lparam pointe vers un MINMAXINFO modifiable.
        WM_GETMINMAXINFO => unsafe { nonclient::min_max_info(window, lparam) },
        WM_NCHITTEST => nonclient::hit_test(window, lparam, default_proc),
        WM_PAINT => {
            paint::paint_window(window);
            0
        }
        WM_DESTROY => {
            teardown(window, |step| step());
            0
        }
        // Fermeture demandée par l'utilisateur (Alt+F4, barre des tâches) : l'application
        // peut la refuser ; sinon Windows la traite comme avant.
        windows_sys::Win32::UI::WindowsAndMessaging::WM_CLOSE
            if !runtime::close_allowed(window) =>
        {
            0
        }
        windows_sys::Win32::UI::WindowsAndMessaging::WM_DROPFILES => {
            let paths = read_dropped_files(wparam);
            if !paths.is_empty() {
                runtime::files_dropped(window, paths);
            }
            0
        }
        // Windows gère les autres messages, dont la fermeture et le fond.
        _ => default_proc(),
    }
}

fn read_dropped_files(wparam: usize) -> Vec<std::path::PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::UI::Shell::{DragFinish, DragQueryFileW, HDROP};

    let hdrop = wparam as HDROP;
    if hdrop.is_null() {
        return Vec::new();
    }
    // SAFETY : `hdrop` est le handle HDROP fourni par `WM_DROPFILES`, libéré par `DragFinish`.
    let count = unsafe { DragQueryFileW(hdrop, u32::MAX, std::ptr::null_mut(), 0) };
    let mut paths = Vec::with_capacity(count as usize);
    for i in 0..count {
        let len = unsafe { DragQueryFileW(hdrop, i, std::ptr::null_mut(), 0) };
        if len == 0 {
            continue;
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = unsafe { DragQueryFileW(hdrop, i, buf.as_mut_ptr(), buf.len() as u32) };
        if copied > 0 {
            paths.push(std::path::PathBuf::from(OsString::from_wide(&buf[..copied as usize])));
        }
    }
    unsafe { DragFinish(hdrop) };
    paths
}
