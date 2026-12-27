import AppWindow from "@lucide/svelte/icons/app-window";
import Bell from "@lucide/svelte/icons/bell";
import Bookmark from "@lucide/svelte/icons/bookmark";
import Calculator from "@lucide/svelte/icons/calculator";
import Calendar from "@lucide/svelte/icons/calendar";
import Camera from "@lucide/svelte/icons/camera";
import ClipboardPaste from "@lucide/svelte/icons/clipboard-paste";
import Code from "@lucide/svelte/icons/code";
import Copy from "@lucide/svelte/icons/copy";
import Download from "@lucide/svelte/icons/download";
import Files from "@lucide/svelte/icons/files";
import Folder from "@lucide/svelte/icons/folder";
import Gamepad from "@lucide/svelte/icons/gamepad-2";
import Globe from "@lucide/svelte/icons/globe";
import Headphones from "@lucide/svelte/icons/headphones";
import Heart from "@lucide/svelte/icons/heart";
import House from "@lucide/svelte/icons/house";
import Image from "@lucide/svelte/icons/image";
import Keyboard from "@lucide/svelte/icons/keyboard";
import Layers from "@lucide/svelte/icons/layers";
import Lock from "@lucide/svelte/icons/lock";
import Mail from "@lucide/svelte/icons/mail";
import Maximize from "@lucide/svelte/icons/maximize";
import MessageCircle from "@lucide/svelte/icons/message-circle";
import Mic from "@lucide/svelte/icons/mic";
import MicOff from "@lucide/svelte/icons/mic-off";
import Moon from "@lucide/svelte/icons/moon";
import Music from "@lucide/svelte/icons/music";
import Play from "@lucide/svelte/icons/play";
import Power from "@lucide/svelte/icons/power";
import Redo from "@lucide/svelte/icons/redo-2";
import RefreshCw from "@lucide/svelte/icons/refresh-cw";
import Save from "@lucide/svelte/icons/save";
import Scissors from "@lucide/svelte/icons/scissors";
import Search from "@lucide/svelte/icons/search";
import Settings from "@lucide/svelte/icons/settings";
import SkipBack from "@lucide/svelte/icons/skip-back";
import SkipForward from "@lucide/svelte/icons/skip-forward";
import Star from "@lucide/svelte/icons/star";
import Sun from "@lucide/svelte/icons/sun";
import Terminal from "@lucide/svelte/icons/terminal";
import Trash from "@lucide/svelte/icons/trash-2";
import Undo from "@lucide/svelte/icons/undo-2";
import Video from "@lucide/svelte/icons/video";
import Volume from "@lucide/svelte/icons/volume-2";
import VolumeX from "@lucide/svelte/icons/volume-x";
import X from "@lucide/svelte/icons/x";
import Zap from "@lucide/svelte/icons/zap";
import Plus from "@lucide/svelte/icons/plus";
import ArrowLeft from "@lucide/svelte/icons/arrow-left";
import Check from "@lucide/svelte/icons/check";
import ZoomIn from "@lucide/svelte/icons/zoom-in";
import Sliders from "@lucide/svelte/icons/sliders-horizontal";
import ListOrdered from "@lucide/svelte/icons/list-ordered";
import Brush from "@lucide/svelte/icons/brush";
import Eraser from "@lucide/svelte/icons/eraser";
import PenTool from "@lucide/svelte/icons/pen-tool";
import Pointer from "@lucide/svelte/icons/mouse-pointer-2";
import Type from "@lucide/svelte/icons/type";
import Bold from "@lucide/svelte/icons/bold";
import Italic from "@lucide/svelte/icons/italic";
import Underline from "@lucide/svelte/icons/underline";
import Crop from "@lucide/svelte/icons/crop";
import Group from "@lucide/svelte/icons/group";
import Film from "@lucide/svelte/icons/film";
import Sigma from "@lucide/svelte/icons/sigma";
import Funnel from "@lucide/svelte/icons/funnel";
import Presentation from "@lucide/svelte/icons/presentation";

/** Names saved in configs. Keep existing names stable so shared configs keep working. */
export const ICONS: Record<string, typeof Play> = {
  play: Play, next: SkipForward, previous: SkipBack, volume: Volume, mute: VolumeX, music: Music,
  headphones: Headphones, mic: Mic, "mic-off": MicOff, video: Video, camera: Camera, image: Image,
  copy: Copy, paste: ClipboardPaste, cut: Scissors, undo: Undo, redo: Redo, save: Save,
  search: Search, refresh: RefreshCw, trash: Trash, download: Download, close: X, maximize: Maximize,
  windows: Layers, app: AppWindow, folder: Folder, files: Files, globe: Globe, terminal: Terminal,
  code: Code, calculator: Calculator, calendar: Calendar, mail: Mail, chat: MessageCircle, bell: Bell,
  settings: Settings, keyboard: Keyboard, lock: Lock, power: Power, sun: Sun, moon: Moon,
  home: House, star: Star, heart: Heart, bookmark: Bookmark, zap: Zap, game: Gamepad,
  plus: Plus, back: ArrowLeft, check: Check, zoom: ZoomIn, dial: Sliders, steps: ListOrdered, brush: Brush, eraser: Eraser, pen: PenTool, pointer: Pointer, type: Type, bold: Bold, italic: Italic, underline: Underline, crop: Crop, group: Group, film: Film, sum: Sigma, filter: Funnel, present: Presentation,
};
