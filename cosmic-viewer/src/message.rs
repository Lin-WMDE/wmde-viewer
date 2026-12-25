// SPDX-License-Identifier: GPL-3.0-only

use cosmic::{
    iced::{
        Size,
        alignment::Horizontal,
        keyboard::{Key, Modifiers},
        widget::scrollable::Viewport,
    },
    widget::{ToastId, color_picker::ColorPickerUpdate, segmented_button},
};
use smol_str::SmolStr;
use std::{path::PathBuf, sync::Arc};
use trash::TrashItem;
use viewer_canvas::CanvasMessage;
use viewer_config::AppTheme;
use viewer_core::ClipboardImage;
use viewer_tools::{
    annotate::{AnnotateColor, AnnotateTool},
    crop::CropRatio,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextMessage {
    About,
    ImageDetails,
    Settings,
}

#[derive(Debug, Clone)]
pub enum WallpaperTarget {
    All,
    Output(String),
}

/// A user's choice in the unsaved-edits prompt shown when leaving a dirty image.
#[derive(Debug, Clone, Copy)]
pub enum UnsavedChoice {
    Save,
    SaveAs,
    Discard,
    Cancel,
}

#[derive(Debug, Clone)]
pub enum ViewerMessage {
    AppTheme(AppTheme),
    CopyToClipboard,
    // WMDE: the file read for the clipboard for copy request N, or the reason it was not, as for
    // WallpaperResult.
    Copied(u64, PathBuf, Result<ClipboardImage, (String, String)>),
    CopyFilePath,
    HoverItem(Option<usize>),
    NavScroll(Viewport),
    Open(PathBuf),
    OpenFileDialog,
    OpenFolderDialog,
    OpenRecent(usize),
    OpenContaining,
    /// WMDE: a link of the Help menu.
    LaunchUrl(&'static str),
    Save,
    SaveAs,
    SavedAs(PathBuf),
    SetWallpaper,
    SetWallpaperOn(PathBuf, WallpaperTarget),
    ShowNavbar(bool),
    CloseWallpaperDialog,
    // WMDE: the error is the reason in the interface language and the detail for the journal.
    WallpaperResult(Result<(), (String, String)>),
    CloseToast(ToastId),
    MoveToTrash,
    UndoTrash(ToastId, Arc<[PathBuf]>),
    UndoTrashStart(Vec<TrashItem>),
    // WMDE: carries the path, so the "moved" toast appears only once the move succeeded. The
    // error is the reason in the interface language and the detail for the journal.
    TrashResult(PathBuf, Result<(), (String, String)>),
    // WMDE: a failure already written to the journal, to be shown as a toast.
    ShowError(String),
    // WMDE: what the file says about itself, for the details drawer, read at a given
    // `details_stamp`.
    DetailsRead(PathBuf, u64, Box<viewer_core::Details>),
    Cancelled,
    Quit,
    CloseRequested,
    Unsaved(UnsavedChoice),
    Nav(NavMessage),
    WindowResized(Size),
    // WMDE: the physical key too, so a binding fires under any layout.
    KeyPressed(
        Key,
        Modifiers,
        Option<SmolStr>,
        cosmic::iced::keyboard::key::Physical,
    ),
    /// WMDE: the `shortcuts_custom` key of the viewer's config changed.
    ShortcutsChanged(crate::key_binds::Shortcuts),
    /// WMDE: an event of one window, run only when it is the main window's: a key pressed in
    /// the framework's About window must not turn or trash the picture, nor its width reach
    /// `window_width`.
    OfWindow(cosmic::iced::window::Id, Box<Self>),
    Image(ImageMessage),
    Context(ContextMessage),
    Canvas(CanvasMessage),
    Edit(EditMessage),
    Surface(cosmic::surface::Action<ViewerMessage>),
    WatcherEvent(crate::watcher::WatcherEvent),
    WatcherRescan,
    TextPaste(String),
}

#[derive(Debug, Clone)]
pub enum NavMessage {
    ScanComplete(PathBuf, Vec<PathBuf>, Option<PathBuf>),
    DirectoryRefreshed(Vec<PathBuf>),
    NavThumbnailShow(usize),
    NavThumbnailHide(usize),
    GridActivate(usize),
    GridFocus(usize),
    // WMDE: one step of the arrow keys: focus, scroll and show, behind the unsaved-edits question.
    Step(usize),
    GridScroll(f32),
}

#[derive(Debug, Clone)]
pub enum ImageMessage {
    // path, width, height (handle is in cache)
    ThumbnailReady(PathBuf, u32, u32),
    ImageReady(PathBuf),
    // WMDE: `reason` is shown in place of the picture, in the interface language, and `detail`
    // goes to the journal; a thumbnail fails quietly.
    LoadError {
        path: PathBuf,
        reason: String,
        detail: String,
    },
    ThumbnailError(PathBuf),
}

#[derive(Debug, Clone)]
pub enum ViewportMessage {
    ZoomIn,
    ZoomOut,
    FitToView,
    Fullscreen,
}

#[derive(Debug, Clone)]
pub enum EditMessage {
    Annotate,
    AnnotateCancel,
    AnnotateApply,
    AnnotateTool(AnnotateTool),
    AnnotateColor(AnnotateColor),
    AnnotateStroke(usize),
    CropRatioPopupToggle,
    Crop,
    CropApply,
    CropCancel,
    CropRatio(CropRatio),
    RotateLeft,
    RotateRight,
    ShapePopupOpen,
    ShapePopupClose,
    StrokePopupToggle,
    ColorPicker(ColorPickerUpdate),
    TextBold,
    TextItalic,
    TextUnderline,
    TextFontSize(usize),
    TextFontFamily(usize),
    TextAlignment(Horizontal),
    TextStyleActivated(segmented_button::Entity),
    TextAlignActivated(segmented_button::Entity),
    TextApply,
    TextCancel,
    ToggleTextFormatMenu,
    ToggleMoveMode,
    Undo,
    Redo,
    RevertAll,
}
