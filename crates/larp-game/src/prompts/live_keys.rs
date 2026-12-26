//! The same movie stays loaded across rebinds and seat changes. Export one
//! reusable face per printable key, and let each visible icon ask for the
//! current face classes through the same lookup as the live device style.

use super::{
    BLACK, Glyph, KeyTable, LOOK_MARKERS, WHITE, cap, controls, icon_number, key_label, label,
};
use larp_core::pad::PadControl;
use larp_formats::abc::{Abc, Body, Code};
use larp_formats::gfx::{self, DrawnSprite};
use std::collections::HashMap;
use std::sync::LazyLock;

pub(super) const PROBE: &[u8] = b"larp_bind.Key_";

fn probe(control: PadControl) -> Vec<u8> {
    [PROBE, (control as usize).to_string().as_bytes()].concat()
}

fn face_name(vk: u8) -> &'static [u8] {
    static NAMES: LazyLock<[Vec<u8>; 256]> =
        LazyLock::new(|| std::array::from_fn(|i| format!("larp_keys.K{i}").into_bytes()));
    &NAMES[usize::from(vk)]
}

pub(super) fn resolve(name: &[u8], table: &KeyTable) -> Option<&'static [u8]> {
    let index = usize::try_from(icon_number(name)?).ok()?;
    Some(match *table.get(index)? {
        0 => LOOK_MARKERS[0],
        vk => face_name(vk),
    })
}

pub(super) fn faces(glyph: &dyn Fn(char) -> Option<Glyph>) -> Vec<DrawnSprite> {
    let mut glyphs = HashMap::new();
    let mut faces = Vec::new();
    for vk in 1..=u8::MAX {
        let Some(text) = key_label(vk) else { continue };
        for ch in text.chars() {
            if let std::collections::hash_map::Entry::Vacant(entry) = glyphs.entry(ch)
                && let Some(g) = glyph(ch)
            {
                entry.insert(g);
            }
        }
        let Some(front) = label(&[text], &glyphs).and_then(|c| gfx::shape(0, BLACK, &c)) else {
            continue;
        };
        if let Some(back) = gfx::shape(0, WHITE, &[cap()]) {
            faces.push(DrawnSprite {
                class: face_name(vk).to_vec(),
                shapes: vec![back, front],
            });
        }
    }
    faces
}

/// A keyboard layer for a single key, a pair, or a four-direction grid.
/// Compare class identities before replacing any children: steady-state
/// frames do not construct display objects.
pub(super) fn icon(
    abc: &mut Abc,
    sprite: &[u32],
    number: u32,
    stock: u32,
    refresh: u32,
) -> Option<u32> {
    let controls = controls(number)?;
    let name = abc.qname(b"larp_live", format!("Keys{number}").as_bytes());
    let container = *sprite.last()?;
    let face = abc.qname(b"", b"larpFace");
    let add = abc.qname(b"", b"addChild");
    let remove = abc.qname(b"", b"removeChild");
    let domain = abc.qname(b"flash.system", b"ApplicationDomain");
    let current = abc.qname(b"", b"currentDomain");
    let definition = abc.qname(b"", b"getDefinition");
    let missing = abc.class_name(LOOK_MARKERS[0])?;
    let show = |class: u32| {
        Code::new()
            .getlocal(0)
            .getlex(class)
            .construct(0)
            .setproperty(face)
            .getlocal(0)
            .getlocal(0)
            .getproperty(face)
            .callpropvoid(add, 1)
    };
    let mut init = Code::new()
        .getlocal(0)
        .pushscope()
        .getlocal(0)
        .constructsuper(0);
    init.0.extend(show(container).0);
    let constructor = Body {
        parameters: 0,
        max_stack: 2,
        locals: 1,
        code: init.returnvoid(),
    };

    let mut slots = vec![face];
    let mut update = Code::new().getlocal(0).pushscope();
    for (i, &control) in controls.iter().enumerate() {
        slots.push(abc.qname(b"", format!("larpKey{i}").as_bytes()));
        update = update
            .getlex(domain)
            .getproperty(current)
            .pushstring(abc.string(&probe(control)))
            .callproperty(definition, 1)
            .setlocal(i as u8 + 1);
    }
    update = update.pushtrue();
    for (i, &slot) in slots.iter().enumerate().skip(1) {
        update = update
            .getlocal(0)
            .getproperty(slot)
            .getlocal(i as u8)
            .strictequals()
            .bitand();
    }
    update = update.if_true(Code::new().returnvoid())?;
    update = update
        .getlocal(0)
        .getlocal(0)
        .getproperty(face)
        .callpropvoid(remove, 1)
        .pushtrue();
    for (i, &slot) in slots.iter().enumerate().skip(1) {
        update = update
            .getlocal(0)
            .getlocal(i as u8)
            .setproperty(slot)
            .getlocal(i as u8)
            .getlex(missing)
            .strictequals()
            .logical_not()
            .bitand();
    }
    // One unbound direction leaves the whole group as a pad picture.
    update = update.logical_not().if_true(show(stock).returnvoid())?;
    update.0.extend(show(container).0);
    let child = slots.len() as u8;
    for i in 0..controls.len() {
        update = update.getlocal(i as u8 + 1).construct(0).setlocal(child);
        if controls.len() > 1 {
            for axis in [b"scaleX", b"scaleY"] {
                update = update
                    .getlocal(child)
                    .pushbyte(1)
                    .pushbyte(2)
                    .divide()
                    .setproperty(abc.qname(b"", axis));
            }
            let x = (i % 2) as u8 * 32;
            let y = if controls.len() == 2 {
                16
            } else {
                (i / 2) as u8 * 32
            };
            update = update
                .getlocal(child)
                .pushbyte(x)
                .setproperty(abc.qname(b"", b"x"))
                .getlocal(child)
                .pushbyte(y)
                .setproperty(abc.qname(b"", b"y"));
        }
        update = update
            .getlocal(0)
            .getproperty(face)
            .getlocal(child)
            .callpropvoid(add, 1);
    }
    let body = Body {
        parameters: 0,
        max_stack: 3,
        locals: u32::from(child) + 1,
        code: update.returnvoid(),
    };
    abc.class(name, sprite, constructor, &slots, vec![(refresh, body)])?;
    Some(name)
}
