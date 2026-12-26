//! Resolve the pad once per binding or seat change. The first key for each
//! control is also its preferred prompt, so a vehicle action precedes fallbacks.

use super::*;
use larp_core::pad::PadControl as C;
use std::cell::RefCell;

const BUTTONS: &[(C, u32)] = &[
    (C::Menu, MENU),
    (C::View, VIEW),
    (C::A, A),
    (C::B, B),
    (C::X, X),
    (C::Y, Y),
    (C::Up, UP),
    (C::Down, DOWN),
    (C::Left, LEFT),
    (C::Right, RIGHT),
    (C::LeftShoulder, LEFT_SHOULDER),
    (C::RightShoulder, RIGHT_SHOULDER),
    (C::LeftStick, LEFT_STICK),
    (C::RightStick, RIGHT_STICK),
];

#[derive(Default)]
pub(super) struct PadLayout {
    keys: [Vec<u8>; C::ALL.len()],
    focus: Vec<u8>,
}

impl PadLayout {
    fn bind(&mut self, control: C, vk: u8) {
        let keys = &mut self.keys[control as usize];
        if vk != 0 && !keys.contains(&vk) {
            keys.push(vk);
        }
    }

    pub(super) fn resolve(cfg: &Bindings, seat: SeatContext, direct: bool) -> Self {
        let seat = if seat.ui_or_wheel {
            SeatContext::default()
        } else {
            seat
        };
        let driving = seat.driving;
        let normal_driving = driving && !seat.cinematic;
        let flight = &cfg.flight;
        let reserved = |vk| {
            (seat.flying && flight.claims(vk))
                || (driving
                    && ((normal_driving && vk == cfg.handbrake_vk)
                        || cfg.vehicle_pedal_keys().any(|pedal| vk_matches(pedal, vk))
                        || cfg.horn_vks.contains(&vk)
                        || cfg.radio_vks.contains(&vk)
                        || cfg.headlights_vks.contains(&vk)))
        };
        let free = |vk| !cfg.claims_key(vk, seat, direct);
        let mut pad = Self::default();
        if driving {
            for (control, keys) in [
                (C::LeftStick, &cfg.horn_vks),
                (C::Left, &cfg.radio_vks),
                (C::B, &cfg.headlights_vks),
            ] {
                for &vk in keys {
                    pad.bind(control, vk);
                }
            }
            if normal_driving {
                pad.bind(C::A, cfg.handbrake_vk);
                if free(0x01) {
                    pad.bind(C::RightShoulder, 0x01);
                }
            }
            pad.bind(C::LeftStickUp, 0x10);
            pad.bind(C::LeftStickDown, 0x11);
        } else if seat.flying {
            for (control, keys) in [
                (C::X, &flight.yaw_left),
                (C::B, &flight.yaw_right),
                (C::RightShoulder, &flight.fire),
                (C::LeftStick, &flight.gear),
                (C::LeftStickUp, &flight.pitch_down),
                (C::LeftStickDown, &flight.pitch_up),
                (C::LeftStickLeft, &flight.roll_left),
                (C::LeftStickRight, &flight.roll_right),
                (C::RightTrigger, &flight.throttle_up),
                (C::LeftTrigger, &flight.throttle_down),
            ] {
                for &vk in keys {
                    pad.bind(control, vk);
                }
            }
        }

        for &(vk, bit) in &cfg.buttons {
            // Ctrl must still send B to close the car phone while leaning.
            if reserved(vk)
                || (driving && matches!(normalize_rebind_vk(vk), 0x10 | 0x11) && bit != B)
            {
                continue;
            }
            if let Some(&(control, _)) = BUTTONS.iter().find(|&&(_, mask)| mask == bit) {
                pad.bind(control, vk);
            }
        }
        pad.focus
            .extend(cfg.focus_vks.iter().copied().filter(|&vk| !reserved(vk)));
        for (control, vk) in [
            (C::RightStick, 0x04),
            (C::LeftShoulder, 0x05),
            (C::RightShoulder, 0x06),
        ] {
            if free(vk) {
                pad.bind(control, vk);
            }
        }
        for (control, key, mouse, pedals) in [
            (
                C::LeftTrigger,
                cfg.left_trigger_vk,
                0x02,
                &cfg.vehicle_brake,
            ),
            (
                C::RightTrigger,
                cfg.right_trigger_vk,
                0x01,
                &cfg.vehicle_throttle,
            ),
        ] {
            if !normal_driving && !is_mouse_vk(key) && free(mouse) {
                pad.bind(control, mouse);
            }
            if driving {
                for &vk in pedals {
                    pad.bind(control, vk);
                }
            }
            if !reserved(key) {
                pad.bind(control, key);
            }
        }
        for (control, vk) in [
            (C::LeftStickUp, cfg.move_up),
            (C::LeftStickDown, cfg.move_down),
            (C::LeftStickLeft, cfg.move_left),
            (C::LeftStickRight, cfg.move_right),
        ] {
            if !(reserved(vk) || driving && matches!(control, C::LeftStickUp | C::LeftStickDown)) {
                pad.bind(control, vk);
            }
        }
        for (control, vk) in [
            (C::RightStickUp, b'I'),
            (C::RightStickLeft, b'J'),
            (C::RightStickDown, b'K'),
            (C::RightStickRight, b'L'),
        ] {
            if free(vk) {
                pad.bind(control, vk);
            }
        }
        pad
    }

    pub(super) fn read(&self, keys: &[KeyState], mb: u32) -> PadState {
        let held = |c: C| any_bound_vk_held(keys, mb, &self.keys[c as usize]);
        let on = |c| f32::from(u8::from(held(c)));
        let mut buttons = 0;
        for &(control, bit) in BUTTONS {
            if held(control) {
                buttons |= bit;
            }
        }
        if any_bound_vk_held(keys, mb, &self.focus) {
            buttons |= LEFT_STICK | RIGHT_STICK;
        }
        let (right_x, right_y) = normalize_unit_circle(
            on(C::RightStickRight) - on(C::RightStickLeft),
            on(C::RightStickUp) - on(C::RightStickDown),
        );
        PadState {
            buttons,
            left_trigger: on(C::LeftTrigger),
            right_trigger: on(C::RightTrigger),
            left_x: on(C::LeftStickRight) - on(C::LeftStickLeft),
            left_y: on(C::LeftStickUp) - on(C::LeftStickDown),
            right_x,
            right_y,
        }
    }

    pub(super) fn prompts(&self) -> Vec<(C, Vec<u8>)> {
        // The right stick is primarily the mouse, not its optional I/J/K/L fallback.
        C::ALL
            .iter()
            .copied()
            .filter(|c| {
                !matches!(
                    c,
                    C::RightStickUp | C::RightStickDown | C::RightStickLeft | C::RightStickRight
                )
            })
            .map(|c| (c, self.keys[c as usize].clone()))
            .collect()
    }

    pub(super) fn driving_prompts(&self, cfg: &Bindings, prompted: u32) -> Vec<(C, Vec<u8>)> {
        let mut keys = self.prompts();
        let answer = answer_prompt(cfg, &[], 0, prompted, A);
        if answer != A {
            for (control, choices) in &mut keys {
                let Some(&(_, bit)) = BUTTONS.iter().find(|(button, _)| button == control) else {
                    continue;
                };
                if bit == A && answer & A == 0 {
                    choices.retain(|&vk| vk != cfg.handbrake_vk);
                } else if bit != A && answer & bit != 0 {
                    choices.insert(0, cfg.handbrake_vk);
                }
            }
        }
        keys
    }
}

struct Cached {
    bindings: Arc<Bindings>,
    seat: SeatContext,
    direct: bool,
    prompted: u32,
    layout: PadLayout,
}

pub(super) fn sample(
    cfg: &Arc<Bindings>,
    seat: SeatContext,
    direct: bool,
    prompted: u32,
    keys: &[KeyState],
    mb: u32,
) -> PadState {
    thread_local! {
        static CACHE: RefCell<Option<Cached>> = const { RefCell::new(None) };
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let prompted =
            if seat.driving && !seat.cinematic && !seat.ui_or_wheel && cfg.handbrake_vk != 0 {
                prompted
            } else {
                0
            };
        if let Some(last) = &*cache
            && Arc::ptr_eq(cfg, &last.bindings)
            && seat == last.seat
            && direct == last.direct
            && prompted == last.prompted
        {
            return last.layout.read(keys, mb);
        }
        let layout = PadLayout::resolve(cfg, seat, direct);
        let labels = if prompted == 0 {
            layout.prompts()
        } else {
            layout.driving_prompts(cfg, prompted)
        };
        larp_game::prompts::use_bound_keys(labels);
        let pad = layout.read(keys, mb);
        *cache = Some(Cached {
            bindings: Arc::clone(cfg),
            seat,
            direct,
            prompted,
            layout,
        });
        pad
    })
}
