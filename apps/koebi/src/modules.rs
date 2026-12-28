//! Modules ([ADR 0033](../../../docs/adr/0033-modules-and-splash-screen.md)): what specializes
//! the application for a particular use, like a plugin compiled in. A module uses the core's
//! tools and editors, presents them its own way, and adds features of its own.
//!
//! - **A module** implements [`Module`]. Every hook has a default, so an empty module only
//!   states who it is ([`ModuleInfo`]). It gives the core features it keeps, turns off or pins
//!   ([`Capabilities`]),
//!   the workspace a new document in it starts in, and what that document starts with
//!   ([`Start`]: its page, its unit system and its color mode).
//! - **The registry** ([`ALL`], [`find`]) holds the modules compiled in: IOF, for orienteering
//!   maps, and Typographie, for type design, both empty shells for now.
//! - **A document's module** is kept in its file (`META`, ADR 0031): opening the file restores
//!   it. A document of a module this version does not have opens in the Classic mode, the
//!   core's alone, and keeps the module's id when it is saved.

mod iof;
mod typographie;

use koebi_doc::transforms::Locks;
use koebi_doc::{ColorMode, Mode, UnitSystem};
use koebi_geom::Vector;
use koebi_i18n::tr;
use koebi_icons::IconId;
use koebi_input::ActionDef;

use crate::document::NEW_PAGE;
use crate::editors::presets::{Preset, WorkspaceLayout};

/// A module: what it is, and how it changes the application for the documents made in it.
pub(crate) trait Module {
    /// Who it is.
    fn info(&self) -> &'static ModuleInfo;

    /// The core features it keeps, turns off or pins: every feature, nothing pinned, by
    /// default.
    fn capabilities(&self) -> Capabilities {
        Capabilities::CORE
    }

    /// The workspace a new document in it starts in: the General preset's by default.
    fn workspace(&self) -> WorkspaceLayout {
        Preset::General.layout()
    }

    /// What a new document in it starts with: an A4 landscape page in millimetres, for screens,
    /// by default.
    fn new_document(&self) -> Start {
        Start::CORE
    }
}

/// Who a module is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ModuleInfo {
    /// Its id, which files keep: lowercase ASCII, never changed once released.
    pub(crate) id: &'static str,
    /// Its name in English, a message to translate.
    name: &'static str,
    /// What it is for, in English, a message to translate.
    description: &'static str,
    /// The icon shown before its name.
    pub(crate) icon: IconId,
    /// Its version.
    pub(crate) version: &'static str,
}

impl ModuleInfo {
    /// The module `id`, `name` and `description` (in English, messages to translate), shown
    /// with `icon`, at `version`.
    pub(crate) const fn new(
        id: &'static str,
        name: &'static str,
        description: &'static str,
        icon: IconId,
        version: &'static str,
    ) -> Self {
        Self {
            id,
            name,
            description,
            icon,
            version,
        }
    }

    /// Its name, in the current language.
    pub(crate) fn name(&self) -> &'static str {
        tr(self.name)
    }

    /// What it is for, in a few words in the current language.
    pub(crate) fn description(&self) -> &'static str {
        tr(self.description)
    }
}

/// The core features a module keeps, turns off or pins for the documents made in it. The core
/// reads them where it offers each feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent switches a module sets, each read where the core offers its feature"
)]
pub(crate) struct Capabilities {
    /// The document's unit system stays the one it started with ([`Start::units`]).
    pub(crate) is_unit_pinned: bool,
    /// Its color mode stays the one it started with ([`Start::color_mode`]).
    pub(crate) is_color_mode_pinned: bool,
    /// The person manages its pages: their names over the canvas, the Page menus (in a
    /// Viewport and in the Outliner), *New Page*. Without, the document keeps the page it
    /// started with, shown as a frame without a name.
    pub(crate) has_pages: bool,
    /// A Viewport's Add menu offers the core's shapes and curves.
    pub(crate) has_core_add_items: bool,
    /// The modes it leaves out, besides Object mode, which is always offered.
    pub(crate) hidden_modes: &'static [Mode],
    /// The tools it leaves out, by their ids ([`crate::tools::Tool::id`]).
    pub(crate) hidden_tools: &'static [&'static str],
    /// The parts whose padlocks it keeps (IOF: a symbol's rotation and scale): they show,
    /// read-only, where the core offers them (the Properties' Object tab, a Viewport's Item
    /// tab), and what they lock still holds against the fields and the transforms.
    pub(crate) pinned_locks: Locks,
    /// It keeps the Outliner's tree: what holds each row. The Outliner's own gestures leave it
    /// as it is (its rows do not drag, its Delete key is not offered, its menus dim what would
    /// move a row or change what holds it); selecting, renaming, hiding, and adding or deleting
    /// objects as a Viewport does, still work. A Viewport's keys (Ctrl+G, parenting) still
    /// restructure: the module's policies veto those.
    pub(crate) is_outliner_tree_locked: bool,
}

impl Capabilities {
    /// The core's: every feature, nothing pinned.
    pub(crate) const CORE: Self = Self {
        is_unit_pinned: false,
        is_color_mode_pinned: false,
        has_pages: true,
        has_core_add_items: true,
        hidden_modes: &[],
        hidden_tools: &[],
        pinned_locks: Locks {
            location: false,
            rotation: false,
            scale: false,
        },
        is_outliner_tree_locked: false,
    };

    /// Whether `mode` is offered: Object mode always is.
    pub(crate) fn offers_mode(&self, mode: Mode) -> bool {
        mode == Mode::Object || !self.hidden_modes.contains(&mode)
    }

    /// Whether the tool `id` is offered.
    pub(crate) fn offers_tool(&self, id: &str) -> bool {
        !self.hidden_tools.contains(&id)
    }

    /// Whether the core offers `action`: what is left out shows no key in the status bar, and
    /// runs from no key or menu.
    pub(crate) fn offers(&self, action: &ActionDef) -> bool {
        crate::editors::viewport::is_offered(action, *self)
            && crate::operations::outliner::is_offered(action, *self)
    }
}

/// What a new document starts with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Start {
    /// Its page's size, in document units (millimetres).
    pub(crate) page: Vector,
    /// The units its lengths are shown in.
    pub(crate) units: UnitSystem,
    /// What its colors are made for.
    pub(crate) color_mode: ColorMode,
}

impl Start {
    /// The core's: an A4 landscape page in millimetres, for screens.
    pub(crate) const CORE: Self = Self {
        page: NEW_PAGE,
        units: UnitSystem::Metric,
        color_mode: ColorMode::Rgb,
    };
}

/// Every module compiled in, in the order they are offered.
pub(crate) const ALL: [&dyn Module; 2] = [&iof::Iof, &typographie::Typographie];

/// The module whose id is `id`: `None` for the Classic mode (an empty id) or a module this
/// version does not have.
pub(crate) fn find(id: &str) -> Option<&'static dyn Module> {
    ALL.iter().copied().find(|module| module.info().id == id)
}

#[cfg(test)]
mod tests;
