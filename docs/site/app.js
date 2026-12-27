/* NotchNeik Landing Page — Exact Icons (app/src/icons.rs), Exact Mascots (app/src/mascot.rs),
   Exact Detached Dock (app/src/pages/header.rs), & All 9 Faithful Notch Pages */
(() => {
  'use strict';

  const FALLBACK_VERSION = '2.2.2';
  const REPO_API_LATEST = 'https://api.github.com/repos/toolbykien/NotchNeik/releases/latest';
  const REPO_RELEASES_LATEST = 'https://github.com/toolbykien/NotchNeik/releases/latest';

  /* Exact 24x24 SVG path data extracted from app/src/icons.rs
     [pathD, isFill] */
  const CIRCLE_9 = 'M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0';
  const SPEAKER = 'M4 9.5h3l4.5-4v13L7 14.5H4z';

  const ICONS = {
    Play: [['M8 5.6v12.8a1.1 1.1 0 0 0 1.7.93l10-6.4a1.1 1.1 0 0 0 0-1.86l-10-6.4A1.1 1.1 0 0 0 8 5.6z', true]],
    Pause: [
      ['M7.2 5h1.6a1.2 1.2 0 0 1 1.2 1.2v11.6a1.2 1.2 0 0 1-1.2 1.2H7.2A1.2 1.2 0 0 1 6 17.8V6.2A1.2 1.2 0 0 1 7.2 5z', true],
      ['M15.2 5h1.6a1.2 1.2 0 0 1 1.2 1.2v11.6a1.2 1.2 0 0 1-1.2 1.2h-1.6a1.2 1.2 0 0 1-1.2-1.2V6.2A1.2 1.2 0 0 1 15.2 5z', true]
    ],
    Next: [
      ['M4.5 6.3v11.4a.9.9 0 0 0 1.4.74l8.3-5.7a.9.9 0 0 0 0-1.48L5.9 5.56a.9.9 0 0 0-1.4.74z', true],
      ['M17 5.5h1.6a.9.9 0 0 1 .9.9v11.2a.9.9 0 0 1-.9.9H17a.9.9 0 0 1-.9-.9V6.4a.9.9 0 0 1 .9-.9z', true]
    ],
    Prev: [
      ['M19.5 6.3v11.4a.9.9 0 0 1-1.4.74l-8.3-5.7a.9.9 0 0 1 0-1.48l8.3-5.7a.9.9 0 0 1 1.4.74z', true],
      ['M5.4 5.5H7a.9.9 0 0 1 .9.9v11.2a.9.9 0 0 1-.9.9H5.4a.9.9 0 0 1-.9-.9V6.4a.9.9 0 0 1 .9-.9z', true]
    ],
    Music: [['M9 18V5.5l11-2V16', false], ['M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0', false], ['M14 16a3 3 0 1 0 6 0a3 3 0 1 0-6 0', false]],
    Lyrics: [['M11 8.5a4.5 4.5 0 1 0 9 0a4.5 4.5 0 1 0-9 0', false], ['M12.3 5.3l6.4 6.4', false], ['M11.2 9.7L4.7 17.7a1.15 1.15 0 0 0 1.6 1.6l8-6.5', false]],
    Timer: [['M4 13a8 8 0 1 0 16 0a8 8 0 1 0-16 0', false], ['M12 9v4l2.5 2.5', false], ['M10 2.5h4', false], ['M19 5.5l1.5 1.5', false]],
    Coffee: [['M5 9h11v5a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5z', false], ['M16 10.5h1.5a2.5 2.5 0 0 1 0 5H16', false], ['M8.5 3.5V6', false], ['M12 3.5V6', false]],
    Tray: [['M4 13l2.4-7.2a1.6 1.6 0 0 1 1.5-1.1h8.2a1.6 1.6 0 0 1 1.5 1.1L20 13', false], ['M4 13v5a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-5', false], ['M4 13h4.5l1.5 2.5h4l1.5-2.5H20', false]],
    ListChecks: [['M11 6h9', false], ['M11 12h9', false], ['M11 18h9', false], ['M3.5 6l1.6 1.6L8 4.7', false], ['M3.5 12l1.6 1.6L8 10.7', false], ['M4 18h3', false]],
    CheckCircle: [[CIRCLE_9, false], ['M8 12.3l2.8 2.8L16.3 9.5', false]],
    Circle: [[CIRCLE_9, false]],
    Plus: [['M12 5v14', false], ['M5 12h14', false]],
    Minus: [['M5 12h14', false]],
    Close: [['M6.5 6.5l11 11', false], ['M17.5 6.5l-11 11', false]],
    Clipboard: [['M9 3.5h6a1 1 0 0 1 1 1V6a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1V4.5a1 1 0 0 1 1-1z', false], ['M16 5h1.5A1.5 1.5 0 0 1 19 6.5v13a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 5 19.5v-13A1.5 1.5 0 0 1 6.5 5H8', false]],
    Copy: [['M9.5 8.5h9A1.5 1.5 0 0 1 20 10v9.5a1.5 1.5 0 0 1-1.5 1.5h-9A1.5 1.5 0 0 1 8 19.5V10a1.5 1.5 0 0 1 1.5-1.5z', false], ['M16 8.5v-3A1.5 1.5 0 0 0 14.5 4h-9A1.5 1.5 0 0 0 4 5.5V15a1.5 1.5 0 0 0 1.5 1.5H8', false]],
    Calendar: [['M5.5 5h13A1.5 1.5 0 0 1 20 6.5v12a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 18.5v-12A1.5 1.5 0 0 1 5.5 5z', false], ['M4 10h16', false], ['M8.5 3v4', false], ['M15.5 3v4', false]],
    Battery: [['M4.5 7h12A1.5 1.5 0 0 1 18 8.5v7a1.5 1.5 0 0 1-1.5 1.5h-12A1.5 1.5 0 0 1 3 15.5v-7A1.5 1.5 0 0 1 4.5 7z', false], ['M21 10.5v3', false]],
    Bolt: [['M13.4 2.5L5 13.6h6.2l-1.3 7.9L19 10.4h-6.3z', true]],
    Headphones: [['M4 18v-5a8 8 0 0 1 16 0v5', false], ['M4 15.5A1.5 1.5 0 0 1 5.5 14H7a1 1 0 0 1 1 1v4.5a1 1 0 0 1-1 1H5.5A1.5 1.5 0 0 1 4 19z', false], ['M20 15.5a1.5 1.5 0 0 0-1.5-1.5H17a1 1 0 0 0-1 1v4.5a1 1 0 0 0 1 1h1.5A1.5 1.5 0 0 0 20 19z', false]],
    Volume: [[SPEAKER, false], ['M15 9a4 4 0 0 1 0 6', false], ['M17.8 6.5a7.5 7.5 0 0 1 0 11', false]],
    Pin: [['M9 4h6l-1 5.5 3 3V14H7v-1.5l3-3z', false], ['M12 14v6', false]],
    PinFill: [['M9 4h6l-1 5.5 3 3V14H7v-1.5l3-3z', true], ['M12 14v6', false]],
    Folder: [['M3.5 7.5A1.5 1.5 0 0 1 5 6h4l2 2h8a1.5 1.5 0 0 1 1.5 1.5v8A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5z', false]],
    File: [['M7.5 3H14l5 5v11.5a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 6 19.5v-15A1.5 1.5 0 0 1 7.5 3z', false], ['M14 3v5h5', false]],
    Trash: [['M4 7h16', false], ['M9.5 7V5a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v2', false], ['M6.5 7l.9 12a1.5 1.5 0 0 0 1.5 1.4h6.2a1.5 1.5 0 0 0 1.5-1.4L17.5 7', false]],
    Undo: [['M9 14L4.5 9.5 9 5', false], ['M4.5 9.5H14a5.5 5.5 0 0 1 0 11h-3', false]],
    Redo: [['M19 9.5l-4-4', false], ['M19 9.5l-4 4', false], ['M19 9.5H9.5a4.8 4.8 0 0 0 0 9.6H12', false]],
    Reset: [['M4 12a8 8 0 1 0 2.4-5.7', false], ['M4 4v4.5h4.5', false]],
    Open: [['M14 4h6v6', false], ['M20 4l-9 9', false], ['M18 14v4.5a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 4 18.5v-11A1.5 1.5 0 0 1 5.5 6H10', false]],
    Drop: [['M12 2.8s6.6 7 6.6 11.8a6.6 6.6 0 0 1-13.2 0C5.4 9.8 12 2.8 12 2.8z', true]],
    ChevronLeft: [['M14.5 6l-6 6 6 6', false]],
    ChevronRight: [['M9.5 6l6 6-6 6', false]],
    Expand: [['M14 4h6v6', false], ['M20 4l-6 6', false], ['M10 20H4v-6', false], ['M4 20l6-6', false]],
    Sun: [['M8 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0', false], ['M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2', false], ['M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4', false]],
    CapsLock: [['M12 4l7 7.5h-4V15H9v-3.5H5z', false], ['M9 19h6', false]],
    Mouse: [['M12 3a5.5 5.5 0 0 1 5.5 5.5v7a5.5 5.5 0 0 1-11 0v-7A5.5 5.5 0 0 1 12 3z', false], ['M6.5 10h11M12 3v7', false]],
    Gamepad: [['M7.5 7.5h9a4.5 4.5 0 0 1 4.5 4.5v2a3 3 0 0 1-5.3 1.9L14.4 14H9.6l-1.3 1.9A3 3 0 0 1 3 14v-2a4.5 4.5 0 0 1 4.5-4.5z', false], ['M8 10.5v3M6.5 12h3', false], ['M15.5 11h.01M17.5 13h.01', false]],
    Palette: [
      ['M12 3a9 9 0 0 0 0 18c1.1 0 1.8-.7 1.8-1.6c0-.5-.2-.9-.5-1.2c-.3-.3-.5-.7-.5-1.2c0-.9.8-1.7 1.7-1.7h2A4.5 4.5 0 0 0 21 10.8C21 6.5 17 3 12 3z', false],
      ['M6.2 12a1.3 1.3 0 1 0 2.6 0a1.3 1.3 0 1 0-2.6 0', true],
      ['M8.7 7.6a1.3 1.3 0 1 0 2.6 0a1.3 1.3 0 1 0-2.6 0', true],
      ['M13.7 7.6a1.3 1.3 0 1 0 2.6 0a1.3 1.3 0 1 0-2.6 0', true]
    ],
    Grid: [['M5 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z', false], ['M15 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z', false], ['M5 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1z', false], ['M15 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1z', false]],
    Bell: [['M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15z', false], ['M10 20.5a2 2 0 0 0 4 0', false]],
    Face: [['M6.6 9.5a1.9 2.4 0 1 0 3.8 0a1.9 2.4 0 1 0-3.8 0', true], ['M13.6 9.5a1.9 2.4 0 1 0 3.8 0a1.9 2.4 0 1 0-3.8 0', true], ['M8.5 16a5 5 0 0 0 7 0', false]],
    Camera: [['M3.5 9A2 2 0 0 1 5.5 7h2.1l1.4-2.2a1 1 0 0 1 .85-.47h4.3a1 1 0 0 1 .85.47L16.4 7h2.1a2 2 0 0 1 2 2v8.5a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z', false], ['M8.5 13.2a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0-7 0', false]],
    Cursor: [['M5.5 4l13 5.8-5.6 1.8-2.3 5.7z', false], ['M13 11.7l5 5', false]],
    Square: [['M4.5 6.5A2 2 0 0 1 6.5 4.5h11a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2h-11a2 2 0 0 1-2-2z', false]],
    ArrowUpRight: [['M6 18L18 6', false], ['M10.5 6H18v7.5', false]],
    Slash: [['M5.5 18.5L18.5 5.5', false]],
    Pen: [['M4 20l4.3-.9L19.1 8.3a1.8 1.8 0 0 0 0-2.5l-.9-.9a1.8 1.8 0 0 0-2.5 0L4.9 15.7z', false], ['M13.5 7.2l3.3 3.3', false]],
    Highlighter: [['M4.5 20h15', false], ['M9 14.5l6.8-6.8a1.5 1.5 0 0 1 2.1 0l1.4 1.4a1.5 1.5 0 0 1 0 2.1L12.5 18H8.2v-2.8z', false]],
    Type: [['M5.5 6.5V5h13v1.5', false], ['M12 5v14', false], ['M9 19h6', false]],
    Bubble: [['M4.5 6.5a2 2 0 0 1 2-2h11a2 2 0 0 1 2 2v7.5a2 2 0 0 1-2 2h-6.8L6.5 19.5V16a2 2 0 0 1-2-2z', false]],
    Hash: [['M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0-17 0', false], ['M12.3 16V8.3l-2 1.4', false]],
    Blur: [
      ['M4.5 4.5h4.2v4.2H4.5z', true], ['M15.3 4.5h4.2v4.2h-4.2z', true], ['M9.9 9.9h4.2v4.2H9.9z', true],
      ['M4.5 15.3h4.2v4.2H4.5z', true], ['M15.3 15.3h4.2v4.2h-4.2z', true],
      ['M10.4 5h3.2v3.2h-3.2z', false], ['M5 10.4h3.2v3.2H5z', false], ['M15.8 10.4H19v3.2h-3.2z', false], ['M10.4 15.8h3.2V19h-3.2z', false]
    ],
    ScanText: [['M4 8.5V6a2 2 0 0 1 2-2h2.5', false], ['M15.5 4H18a2 2 0 0 1 2 2v2.5', false], ['M20 15.5V18a2 2 0 0 1-2 2h-2.5', false], ['M8.5 20H6a2 2 0 0 1-2-2v-2.5', false], ['M8 9h8', false], ['M8 12h8', false], ['M8 15h5', false]],
    Search: [['M4.5 11a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0-13 0', false], ['M15.7 15.7L20 20', false]],
    Cloud: [['M7 18h10a4 4 0 0 0 .8-7.9A5.5 5.5 0 0 0 7.2 8.7A3.5 3.5 0 0 0 7 18Z', false]],
    Activity: [['M3 12h4l2.5-6l4 12l2.5-6H21', false]],
    Video: [['M3 7a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z', false], ['M16 10l5-3v10l-5-3Z', false]],
    Gear: [['M10.25 5.22L10.43 2.63A9.5 9.5 0 0 1 13.57 2.63L13.75 5.22A7 7 0 0 1 15.55 5.97L17.52 4.27A9.5 9.5 0 0 1 19.73 6.48L18.03 8.45A7 7 0 0 1 18.78 10.25L21.37 10.43A9.5 9.5 0 0 1 21.37 13.57L18.78 13.75A7 7 0 0 1 18.03 15.55L19.73 17.52A9.5 9.5 0 0 1 17.52 19.73L15.55 18.03A7 7 0 0 1 13.75 18.78L13.57 21.37A9.5 9.5 0 0 1 10.43 21.37L10.25 18.78A7 7 0 0 1 8.45 18.03L6.48 19.73A9.5 9.5 0 0 1 4.27 17.52L5.97 15.55A7 7 0 0 1 5.22 13.75L2.63 13.57A9.5 9.5 0 0 1 2.63 10.43L5.22 10.25A7 7 0 0 1 5.97 8.45L4.27 6.48A9.5 9.5 0 0 1 6.48 4.27L8.45 5.97A7 7 0 0 1 10.25 5.22Z', false], ['M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0', false]]
  };

  function iconSvg(name, size = 14) {
    const parts = ICONS[name] || [];
    const inner = parts.map(([d, isFill]) =>
      isFill
        ? `<path d="${d}" fill="currentColor"/>`
        : `<path d="${d}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`
    ).join('');
    return `<svg width="${size}" height="${size}" viewBox="0 0 24 24" aria-hidden="true">${inner}</svg>`;
  }

  /* Exact Mascot Faces derived from app/src/mascot.rs (150x30 dp coordinate space) */
  function mascotFaceSvg(kind, smile = false, darkInk = false, w = 150, h = 30) {
    const white = darkInk ? '#0F172A' : 'rgba(255,255,255,0.96)';
    const earOuter = darkInk ? 'rgba(15,23,42,0.75)' : 'rgba(255,255,255,0.82)';
    const whisker = darkInk ? 'rgba(15,23,42,0.42)' : 'rgba(255,255,255,0.45)';
    const pupilInk = darkInk ? '#F8FAFC' : '#0B0F1A';
    const cx = 75;
    let body = '';

    if (kind === 'bolitas') {
      const cy = 14;
      [-1, 1].forEach((s) => {
        const ex = cx + s * 12;
        if (smile) {
          body += `<path d="M${ex - 5} ${cy + 2} A6 6 0 0 1 ${ex + 5} ${cy + 2}" fill="none" stroke="${white}" stroke-width="1.8" stroke-linecap="round"/>`;
        } else {
          body += `<rect x="${ex - 5.3}" y="${cy - 5.3}" width="10.6" height="10.6" rx="5.3" fill="${white}"/>`;
          body += `<circle cx="${ex + 0.7}" cy="${cy + 0.5}" r="2.4" fill="${darkInk ? '#F8FAFC' : '#000'}"/>`;
        }
        body += `<rect x="${cx + s * 23 - 2.7}" y="${cy + 6 - 1.5}" width="5.4" height="3" rx="1.5" fill="#FF7A59" opacity="0.85"/>`;
      });
    } else if (kind === 'neko') {
      const cy = 15.2;
      [-1, 1].forEach((s) => {
        const ex = cx + s * 12;
        const earX = ex + s * 4.5;
        const tipX = earX + s * 0.8;
        const tipY = cy - 11.2;
        body += `<path d="M${earX - s * 3.8} ${cy - 6.8} L${tipX} ${tipY} L${earX + s * 3.8} ${cy - 6.4}" fill="none" stroke="${earOuter}" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>`;
        body += `<circle cx="${earX + s * 0.2}" cy="${cy - 8.4}" r="1.3" fill="#F472B6" opacity="0.65"/>`;
        if (smile) {
          body += `<path d="M${ex - 4.8} ${cy + 1.8} A5.6 5.6 0 0 1 ${ex + 4.8} ${cy + 1.8}" fill="none" stroke="${white}" stroke-width="1.8" stroke-linecap="round"/>`;
        } else {
          body += `<rect x="${ex - 4.9}" y="${cy - 4.4}" width="9.8" height="8.8" rx="4.4" fill="${white}"/>`;
          body += `<rect x="${ex - 1.1}" y="${cy - 2.4}" width="2.2" height="5.2" rx="1.1" fill="${pupilInk}"/>`;
        }
        body += `<line x1="${cx + s * 21.5}" y1="${cy + 2.2}" x2="${cx + s * 28.5}" y2="${cy + 1.0}" stroke="${whisker}" stroke-width="1" stroke-linecap="round"/>`;
        body += `<line x1="${cx + s * 21.5}" y1="${cy + 4.4}" x2="${cx + s * 28.0}" y2="${cy + 5.2}" stroke="${whisker}" stroke-width="1" stroke-linecap="round"/>`;
        body += `<rect x="${cx + s * 19.5 - 2.5}" y="${cy + 6 - 1.3}" width="5" height="2.6" rx="1.3" fill="#F472B6" opacity="0.72"/>`;
      });
      body += `<circle cx="${cx}" cy="${cy + 3.2}" r="1.4" fill="#F472B6"/>`;
    } else if (kind === 'pixel') {
      const cy = 14.5;
      [-1, 1].forEach((s) => {
        const ex = cx + s * 12;
        if (smile) {
          body += `<path d="M${ex - 4.8} ${cy + 2.2} L${ex} ${cy - 3.6} L${ex + 4.8} ${cy + 2.2}" fill="none" stroke="#22D3EE" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`;
        } else {
          body += `<circle cx="${ex}" cy="${cy}" r="8" fill="#22D3EE" opacity="0.22"/>`;
          body += `<rect x="${ex - 4.5}" y="${cy - 4.5}" width="9" height="9" rx="2.2" fill="#22D3EE"/>`;
          body += `<rect x="${ex - 3.0}" y="${cy - 2.7}" width="3.6" height="1.5" rx="0.75" fill="#fff" opacity="0.72"/>`;
        }
        body += `<rect x="${cx + s * 22.5 - 2}" y="${cy + 5.8 - 1.1}" width="4" height="2.2" rx="1.1" fill="#A855F7" opacity="0.85"/>`;
      });
    } else if (kind === 'kitsune') {
      const cy = 15.4;
      const cream = darkInk ? '#B45309' : '#FDE68A';
      const gold = '#FBBF24';
      const amber = '#FF9F0A';
      [-1, 1].forEach((s) => {
        const ex = cx + s * 12.2;
        const earBase = cx + s * 17.5;
        const tipX = earBase + s * 5.2;
        const tipY = cy - 11.4;
        body += `<path d="M${earBase - s * 3.6} ${cy - 6.2} L${tipX} ${tipY} L${earBase + s * 4.4} ${cy - 4.8}" fill="none" stroke="${cream}" stroke-width="1.4" opacity="0.85" stroke-linecap="round" stroke-linejoin="round"/>`;
        body += `<line x1="${earBase - s * 1.1}" y1="${cy - 6.8}" x2="${earBase + s * 3.2}" y2="${cy - 9.4}" stroke="${amber}" stroke-width="1.2" opacity="0.7" stroke-linecap="round"/>`;
        if (smile) {
          body += `<path d="M${ex - 4.8} ${cy + 1.8} A5.6 5.6 0 0 1 ${ex + 4.8} ${cy + 1.8}" fill="none" stroke="${cream}" stroke-width="1.8" stroke-linecap="round"/>`;
        } else {
          body += `<rect x="${ex - 5.3}" y="${cy - 4.8}" width="10.6" height="9.6" rx="4.8" fill="${gold}"/>`;
          body += `<circle cx="${ex}" cy="${cy + 0.4}" r="2.3" fill="${pupilInk}"/>`;
          body += `<circle cx="${ex - 0.9}" cy="${cy - 1.1}" r="0.9" fill="#fff" opacity="0.92"/>`;
        }
        body += `<rect x="${cx + s * 22.5 - 2.7}" y="${cy + 5.6 - 1.4}" width="5.4" height="2.8" rx="1.4" fill="${amber}" opacity="0.78"/>`;
      });
      body += `<circle cx="${cx}" cy="${cy + 3.5}" r="1.3" fill="#FDBA74"/>`;
    } else {
      // mochi
      const cy = 14.2;
      [-1, 1].forEach((s) => {
        const ex = cx + s * 12.5;
        if (smile) {
          body += `<path d="M${ex - 5.2} ${cy + 2.0} A6 6 0 0 1 ${ex + 5.2} ${cy + 2.0}" fill="none" stroke="${white}" stroke-width="1.8" stroke-linecap="round"/>`;
        } else {
          body += `<rect x="${ex - 5.8}" y="${cy - 5.8}" width="11.6" height="11.6" rx="5.8" fill="${white}"/>`;
          body += `<circle cx="${ex}" cy="${cy + 0.2}" r="3.6" fill="${pupilInk}"/>`;
          body += `<circle cx="${ex - 1.3}" cy="${cy - 1.2}" r="1.5" fill="${white}" opacity="0.96"/>`;
          body += `<circle cx="${ex + 1.3}" cy="${cy + 1.5}" r="0.8" fill="${white}" opacity="0.9"/>`;
        }
        body += `<rect x="${cx + s * 23 - 3}" y="${cy + 6.2 - 1.6}" width="6" height="3.2" rx="1.6" fill="#FDA4AF" opacity="0.88"/>`;
      });
      body += `<path d="M${cx - 2.2} ${cy + 3.8} A2.6 2.6 0 0 0 ${cx + 2.2} ${cy + 3.8}" fill="none" stroke="${white}" stroke-width="1.2" opacity="0.85" stroke-linecap="round"/>`;
    }

    return `<svg width="${w}" height="${h}" viewBox="0 0 150 30" aria-hidden="true">${body}</svg>`;
  }

  function ringSvg(pct, color, size = 18, stroke = 2.4) {
    const r = (size - stroke) / 2;
    const c = 2 * Math.PI * r;
    const dash = (Math.max(0, Math.min(100, pct)) / 100) * c;
    return `<svg class="ring-svg" width="${size}" height="${size}" viewBox="0 0 ${size} ${size}" aria-hidden="true">
      <circle cx="${size / 2}" cy="${size / 2}" r="${r}" fill="none" stroke="${color}" stroke-opacity="0.28" stroke-width="${stroke}"/>
      <circle cx="${size / 2}" cy="${size / 2}" r="${r}" fill="none" stroke="${color}" stroke-width="${stroke}" stroke-linecap="round" stroke-dasharray="${dash.toFixed(1)} ${c.toFixed(1)}"/>
    </svg>`;
  }

  const MINI_QR_SVG = `<svg width="100%" height="100%" viewBox="0 0 21 21" fill="#000" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
    <rect x="0" y="0" width="7" height="7" rx="1"/><rect x="1" y="1" width="5" height="5" fill="#fff"/><rect x="2" y="2" width="3" height="3"/>
    <rect x="14" y="0" width="7" height="7" rx="1"/><rect x="15" y="1" width="5" height="5" fill="#fff"/><rect x="16" y="2" width="3" height="3"/>
    <rect x="0" y="14" width="7" height="7" rx="1"/><rect x="1" y="15" width="5" height="5" fill="#fff"/><rect x="2" y="16" width="3" height="3"/>
    <rect x="9" y="1" width="1.6" height="1.6"/><rect x="11" y="3" width="1.6" height="1.6"/><rect x="9" y="5" width="2" height="2"/>
    <rect x="2" y="9" width="2" height="2"/><rect x="6" y="9" width="2" height="1.6"/><rect x="9" y="9" width="3" height="3"/>
    <rect x="14" y="9" width="2" height="2"/><rect x="18" y="9" width="2" height="2"/><rect x="10" y="14" width="2" height="2"/>
    <rect x="14" y="13" width="2" height="2"/><rect x="17" y="15" width="2" height="2"/><rect x="12" y="18" width="2" height="2"/>
    <rect x="16" y="19" width="4" height="2"/><rect x="9" y="17" width="1.8" height="3"/><rect x="19" y="12" width="2" height="2"/>
  </svg>`;

  /* Exact PageKind::ALL order from app/src/pages/mod.rs */
  const PAGE_DEFS = [
    { key: 'music', icon: 'Music', vi: 'Nhạc', en: 'Music' },
    { key: 'pomodoro', icon: 'Timer', vi: 'Pomodoro', en: 'Pomodoro' },
    { key: 'water', icon: 'Drop', vi: 'Nước', en: 'Water' },
    { key: 'shelf', icon: 'Tray', vi: 'Kệ tệp', en: 'Shelf' },
    { key: 'todo', icon: 'ListChecks', vi: 'Việc', en: 'Tasks' },
    { key: 'devices', icon: 'Battery', vi: 'Thiết bị', en: 'Devices' },
    { key: 'clipboard', icon: 'Clipboard', vi: 'Nhớ tạm', en: 'Clips' },
    { key: 'dashboard', icon: 'Grid', vi: 'Tiện ích', en: 'Widgets' }
  ];

  const I18N = {
    vi: {
      page_title: 'NotchNeik — Thanh Notch sống động, siêu nhẹ và đa năng cho Windows 10/11',
      nav_sim: 'Trải nghiệm', nav_features: 'Tính năng', nav_shortcuts: 'Phím tắt', nav_privacy: 'Quyền riêng tư', nav_download: 'Tải xuống', nav_cta: 'Tải miễn phí',
      hero_badge_rest: 'Miễn phí & Mã nguồn mở · Windows 10 & 11',
      hero_title: 'Thanh Notch sống động, siêu nhẹ và đa năng cho Windows',
      hero_subtitle: 'Gói gọn điều khiển nhạc kèm lời karaoke, quay video màn hình MP4, đọc chữ từ ảnh chụp, nhắc việc và chia sẻ tệp qua mã QR ngay ở cạnh trên màn hình. Khởi động tức thì, cực kỳ nhẹ máy và tự động ẩn khi bạn xem phim hay chơi game toàn màn hình.',
      hero_cta_x64: 'Tải cho Windows (64-bit)', hero_cta_arm64: 'Tải cho Windows ARM', hero_cta_github: 'Xem trên GitHub',

      ctrl_state: 'Trạng thái', ctrl_expanded: 'Mở rộng', ctrl_closed: 'Thu gọn', ctrl_rest: 'Nghỉ · Linh vật',
      ctrl_shape: 'Hình dáng', ctrl_notch: 'Notch cổ điển', ctrl_pill: 'Viên thuốc nổi',
      ctrl_look: 'Phong cách kính', look_classic: 'Cổ điển', look_smoke: 'Khói', look_frost: 'Kính mờ', look_liquid: 'Kính lỏng', look_light: 'Sáng',
      ctrl_mascot: 'Linh vật', ctrl_rec_toggle: 'Đang quay MP4',

      metric1_val: 'Siêu nhẹ & Mượt mà', metric1_lbl: 'Hoạt động êm ái, gần như không tốn RAM & pin laptop',
      metric2_val: '8+ Tiện ích sẵn có', metric2_lbl: 'Nhạc karaoke, quay MP4 60 FPS, kệ tệp, lịch Âm…',
      metric3_val: 'Đọc chữ không cần mạng', metric3_lbl: 'Trích xuất chữ tiếng Việt từ ảnh chụp ngay trên máy',
      metric4_val: 'An toàn & Riêng tư', metric4_lbl: 'Chạy ngay không cần quyền Admin, dữ liệu lưu trên máy',

      feat_eyebrow: 'TÍNH NĂNG NỔI BẬT',
      feat_title: 'Mọi tiện ích hằng ngày, gói gọn ngay cạnh trên màn hình',
      feat_desc: 'Từ nghe nhạc, ghi chú, hẹn giờ tập trung cho đến chụp và quay màn hình — tất cả đều nằm ngay tầm tay mà không làm vướng không gian làm việc của bạn.',

      pv1_l1: 'Trên đỉnh màn hình tĩnh lặng', pv1_l2: 'Ánh sáng cực quang khẽ chạm', pv1_trans: 'Aurora light gently touches the screen', pv1_l3: 'Từng giai điệu ngân vang dịu dàng', pv1_recog: 'Aurora Night — NotchNeik OST',
      pv2_annot: 'Chú thích tiếng Việt', pv2_ocr: 'Đọc chữ', pv2_mosaic: 'Ô vuông', pv2_blur: 'Mờ mịn',
      pv3_closed: 'CN, 27 Thg 12 (19/11 ÂL) · 08:49', pv3_cond: 'Ít mây', pv3_date: '27 Thg 12', pv3_city: 'TP. Hồ Chí Minh',
      pv4_img: 'Ảnh · 1420×800', pv4_txt: 'Họp nhóm thiết kế lúc 15:00',
      pv5_caps: 'Đã bật Caps Lock', pv5_connected: 'Đã kết nối',
      pv6_search: 'Tìm cài đặt… (Ctrl+F)', pv6_s1: 'Chung', pv6_s2: 'Giao diện', pv6_s3: 'Linh vật', pv6_s4: 'Quay/Chụp',

      f1_title: 'Điều khiển Nhạc, Lời Karaoke & Tìm bài hát',
      f1_desc: 'Điều khiển nhạc và video đang phát trên Spotify, YouTube hay mọi trình duyệt. Xem lời bài hát chạy theo từng chữ kiểu karaoke kèm bản dịch song ngữ, tự động khớp nhịp MV và nhận diện nhanh giai điệu đang phát xung quanh chỉ với một cú nhấp.',
      f1_tag_1: 'Lời nhạc Karaoke', f1_tag_2: 'Dịch song ngữ', f1_tag_3: 'Tự khớp nhịp MV', f1_tag_shazam: 'Nhận diện bài hát',
      f2_title: 'Quay màn hình MP4, Chụp ảnh & Đọc chữ',
      f2_desc: 'Quay video màn hình MP4 sắc nét 60 khung hình/giây kèm tiếng máy tính và micro, tự động đưa video vừa quay lên Kệ tệp để gửi ngay. Khi chụp ảnh màn hình, bạn có thể vẽ khung, thêm chữ tiếng Việt, che mờ thông tin nhạy cảm hoặc trích xuất văn bản từ ảnh mà không cần Internet.',
      f2_tag_1: 'Quay MP4 60 FPS', f2_tag_2: 'Thu âm máy & micro', f2_tag_3: 'Đọc chữ từ ảnh', f2_tag_vn: 'Vẽ & che mờ nhanh',
      f3_title: 'Bảng tiện ích nhanh & Lịch Âm Việt Nam',
      f3_desc: 'Xem nhanh Thời tiết, mức dùng máy, đồng hồ Pomodoro, lượng nước uống, Lịch và pin thiết bị trong hai ô tiện ích linh hoạt. Tích hợp sẵn Lịch Âm Việt Nam để bạn bật xem trên lịch tháng, bảng tổng quan hoặc ngay trên thanh Notch thu gọn.',
      f3_tag_lunar: 'Lịch Âm Việt Nam', f3_tag_2: 'Thời tiết trực tiếp', f3_tag_3: '6 tiện ích mini',
      f4_title: 'Lịch sử sao chép, Ghi chú & Gửi tệp qua QR',
      f4_desc: 'Xem lại văn bản và hình ảnh vừa sao chép để kéo thả nhanh sang ứng dụng khác, hoặc lưu lại các ghi chú và đường dẫn quan trọng. Kệ tệp giúp giữ tạm tài liệu đang làm dở và gửi thẳng sang điện thoại chung Wi-Fi chỉ bằng một lần quét mã QR.',
      f4_tag_1: 'Lưu chữ & ảnh copy', f4_tag_2: 'Quét QR nhận tệp', f4_tag_notes: 'Ghi chú ghim',
      f5_title: 'Tập trung, Pin Bluetooth & Thông báo gọn gàng',
      f5_desc: 'Hẹn giờ làm việc Pomodoro, nhắc uống nước đều đặn mỗi ngày và quản lý công việc theo lịch trực quan. Theo dõi phần trăm pin tai nghe, chuột hay tay cầm không dây, đồng thời hiển thị thanh âm lượng, độ sáng và báo Caps Lock thật tinh tế.',
      f5_tag_1: 'Pomodoro & Nhắc nước', f5_tag_2: 'Pin tai nghe & chuột', f5_tag_3: 'Âm lượng & Độ sáng',
      f6_title: '5 Phong cách kính & Linh vật đáng yêu',
      f6_desc: 'Tùy biến kiểu dáng Notch cổ điển hoặc Viên thuốc nổi cùng 5 hiệu ứng mặt kính sang trọng hợp mọi hình nền. Khi không bận việc, một trong 5 người bạn nhỏ Bolitas, Neko, Pixel, Kitsune hoặc Mochi sẽ nằm nghỉ ngay trên thanh Notch và mỉm cười khi bạn chạm vào.',
      f6_tag_1: '5 Phong cách kính', f6_tag_2: '5 Linh vật tương tác', f6_tag_3: 'Tìm nhanh cài đặt',

      sc_eyebrow: 'THAO TÁC & PHÍM TẮT', sc_title: 'Làm chủ mọi tiện ích chỉ trong một giây',
      sc_desc: 'Tất cả thao tác chuột và phím tắt đều được thiết kế trực quan, có thể tùy chỉnh lại trong cửa sổ Cài đặt.',
      sc1_k: 'Rê chuột / Nhấp', sc1_v: 'Mở thanh điều khiển từ Notch đóng.',
      sc2_k: 'Rê cạnh dưới Notch mở', sc2_v: 'Hiện thanh dock nổi tách rời (8 tab, Cài đặt, Ghim & nút Quay).',
      sc3_k: 'Nhấp đơn / Nhấp đúp', sc3_v: 'Đóng Notch hoặc ghim/bỏ ghim giữ Notch luôn mở tại khoảng trống.',
      sc4_k: 'Nút tròn đỏ nhấp nháy', sc4_v: 'Điều khiển dừng/lưu video MP4 trong khi vẫn dùng được các tab khác.',
      sc5_k: 'Chuột phải lên Notch', sc5_v: 'Bật/tắt chế độ tối giản hoặc chuyển sang tab tiếp theo (tùy chọn).',
      sc6_k: 'Kéo chuột trái', sc6_v: 'Di chuyển tự do vị trí Notch ở bất kỳ đâu trên màn hình.',
      sc7_v: 'Chụp màn hình (ẩn Notch) — phím tắt mặc định.',
      sc8_v: 'Chụp màn hình (kèm Notch) — phím tắt mặc định.',
      sc9_v: 'Tìm kiếm nhanh tùy chọn trong cửa sổ Cài đặt.',

      exp_eyebrow: 'TRẢI NGHIỆM MƯỢT MÀ', exp_title: 'Tinh tế từng khoảnh khắc, không làm phiền bạn',
      exp_desc: 'NotchNeik được chăm chút để hòa vào màn hình Windows tự nhiên như một tính năng có sẵn của máy — luôn sẵn sàng khi bạn cần và lặng lẽ nhường chỗ khi bạn tập trung.',
      exp1_t: 'Tự ẩn khi xem phim & chơi game',
      exp1_d: 'Tự động biến mất khi bạn mở video, thuyết trình hoặc trò chơi toàn màn hình để không bao giờ che khuất nội dung.',
      exp2_t: 'Nhẹ nhàng cho cả máy bàn lẫn laptop',
      exp2_d: 'Khởi động trong tích tắc, vận hành êm ái cả ngày dài mà không làm chậm máy hay hao pin.',
      exp3_t: 'Đẹp sắc nét trên mọi màn hình',
      exp3_d: 'Hỗ trợ màn hình độ phân giải cao, nhiều màn hình cùng lúc và cho phép kéo đặt thanh Notch ở bất kỳ vị trí nào bạn thích.',

      priv_eyebrow: 'QUYỀN RIÊNG TƯ', priv_title: 'Dữ liệu của bạn luôn thuộc về bạn',
      p1_t: 'Lưu trữ ngay trên máy tính:', p1_d: 'công việc, ghi chú, lịch sử uống nước, kệ tệp và mọi tùy chỉnh cá nhân đều được lưu trực tiếp trên máy của bạn, không tải lên đám mây.',
      p2_t: 'Không theo dõi, không cần quyền Admin:', p2_d: 'ứng dụng chạy an toàn như một tiện ích thông thường, không thu thập thói quen sử dụng và không ghi lại thao tác bàn phím.',
      p3_t: 'Tự động bỏ qua mật khẩu nhạy cảm:', p3_d: 'lịch sử sao chép tự động nhận biết và không lưu lại mật khẩu khi bạn sao chép từ các ứng dụng quản lý mật khẩu.',
      p4_t: 'Chỉ kết nối mạng khi thật sự cần:', p4_d: 'chỉ dùng Internet cho các tính năng bạn chọn như tải lời bài hát, nhận diện nhạc, cập nhật thời tiết hoặc kiểm tra phiên bản mới.',
      p5_t: 'Đọc chữ & chia sẻ tệp an toàn:', p5_d: 'tính năng đọc chữ từ ảnh hoạt động hoàn toàn trên máy. Chia sẻ tệp bằng mã QR chỉ mở trong mạng Wi-Fi nhà bạn lúc bạn bật và đóng ngay khi tắt.',

      dl_eyebrow: 'TẢI XUỐNG MIỄN PHÍ', dl_title: 'Bắt đầu sử dụng chỉ trong vài giây',
      dl_desc: 'Hoàn toàn miễn phí cho Windows 10 và Windows 11. Không quảng cáo, không cần cài đặt phức tạp và hỗ trợ kiểm tra bản mới ngay trong phần Cài đặt.',
      dl_recommended: 'Khuyên dùng', dl_x64_sub: 'Phổ biến nhất · Intel / AMD',
      dl_x64_title: 'Dành cho hầu hết máy tính Windows',
      dl_x64_note: 'Phù hợp với đại đa số PC và laptop Windows 10/11 hiện nay. Chỉ cần tải về, giải nén là mở dùng ngay.',
      dl_btn_x64: 'Tải xuống cho Windows (64-bit)',
      dl_arm_sub: 'Snapdragon / Surface ARM', dl_arm_badge: 'Tối ưu pin',
      dl_arm_title: 'Dành cho laptop Windows chip ARM',
      dl_arm_note: 'Phiên bản tối ưu riêng cho các dòng laptop mỏng nhẹ dùng chip Snapdragon X, Copilot+ PC và Surface Pro ARM.',
      dl_btn_arm64: 'Tải xuống cho Windows ARM',
      qs_title: '3 bước đơn giản để bắt đầu',
      qs1_t: 'Tải về & giải nén', qs1_d: 'Tải phiên bản phù hợp với máy của bạn ở trên và giải nén vào thư mục bất kỳ.',
      qs2_t: 'Mở NotchNeik', qs2_d: 'Nhấp đúp vào ứng dụng — thanh Notch sẽ xuất hiện ngay ở cạnh trên màn hình mà không cần cài đặt.',
      qs3_t: 'Tùy chỉnh theo ý thích', qs3_d: 'Chọn phong cách kính, linh vật yêu thích và bật khởi động cùng Windows trong mục Cài đặt.',
      dl_oss_note: 'NotchNeik là phần mềm miễn phí và mã nguồn mở.', dl_oss_link: 'Tìm hiểu thêm trên GitHub →',
      footer_desc: 'Thanh Notch sống động, gọn nhẹ và đa năng cho Windows 10 & 11. Miễn phí và mã nguồn mở.',
      footer_built: 'Thiết kế dành riêng cho người dùng Windows 10 & 11',

      // Simulator dynamic text
      sim_shazam_listening: 'Đang nghe…', sim_shazam_found: 'Aurora Night — NotchNeik OST',
      sim_w_weather: 'Thời tiết', sim_w_sys: 'Hệ thống', sim_w_pomo: 'Pomodoro', sim_w_water: 'Nước', sim_w_calendar: 'Lịch', sim_w_devices: 'Thiết bị',
      sim_w_lunar_val: '19/11 ÂL', sim_w_lunar_sub: 'Bính Ngọ · Đông Chí', sim_w_cond: 'Ít mây', sim_w_city: 'TP. Hồ Chí Minh', sim_w_date_cal: '27 Thg 12',
      pomo_focus: 'Tập trung', pomo_short: 'Nghỉ ngắn', pomo_of: 'trên',
      water_drink: 'Uống', water_rem: 'Nhắc nhở', water_of: '/',
      shelf_items: 'mục', shelf_select: 'Chọn', shelf_clear: 'Bỏ tất cả', shelf_sure: 'Chắc chắn?', shelf_folder: 'Thư mục',
      sim_shelf_stop: 'Dừng', sim_shelf_qr_cap: 'Quét bằng điện thoại (cùng Wi-Fi)', shelf_copied: 'Đã sao chép',
      todo_today: 'hôm nay', todo_ph: 'Thêm công việc…', todo_cal: 'Lịch',
      todo_1: 'Gửi báo cáo tuần cho nhóm', todo_2: 'Kiểm tra pin tai nghe trước giờ họp', todo_3: 'Chuyển ảnh sang điện thoại qua QR',
      dev_charging: 'đang sạc', dev_just_now: 'vừa mới thấy', dev_rescan: 'Quét lại thiết bị',
      clip_tab_hist: 'Nhớ tạm', clip_tab_notes: 'Ghi chú', clip_clear: 'Xóa tất cả', clip_copied: 'Đã sao chép',
      clip_img: 'Ảnh · 1420×800', note_ph: 'Ghi chú hoặc link https://...',
      rec_active: 'Đang quay', rec_paused: 'Đã tạm dừng', rec_pause: 'Tạm dừng', rec_resume: 'Tiếp tục', rec_stop: 'Dừng & lưu', rec_cancel: 'Hủy bản quay', rec_sub: 'Video MP4 sắc nét · 60 FPS'
    },
    en: {
      page_title: 'NotchNeik — Living, lightweight, all-in-one Notch for Windows 10/11',
      nav_sim: 'Preview', nav_features: 'Features', nav_shortcuts: 'Shortcuts', nav_privacy: 'Privacy', nav_download: 'Download', nav_cta: 'Get it free',
      hero_badge_rest: 'Free & Open Source · Windows 10 & 11',
      hero_title: 'A living, lightweight, all-in-one Notch for Windows',
      hero_subtitle: 'Keep music controls with karaoke lyrics, MP4 screen recording, offline text capture, daily tasks, and QR file sharing right at the top edge of your screen. Instant startup, ultra-light on your PC, and automatically hides during fullscreen movies and games.',
      hero_cta_x64: 'Download for Windows (64-bit)', hero_cta_arm64: 'Download for Windows ARM', hero_cta_github: 'View on GitHub',

      ctrl_state: 'State', ctrl_expanded: 'Expanded', ctrl_closed: 'Closed', ctrl_rest: 'Rest · Mascot',
      ctrl_shape: 'Shape', ctrl_notch: 'Classic Notch', ctrl_pill: 'Floating Pill',
      ctrl_look: 'Glass Style', look_classic: 'Classic', look_smoke: 'Smoke', look_frost: 'Frost', look_liquid: 'Liquid', look_light: 'Light',
      ctrl_mascot: 'Mascot', ctrl_rec_toggle: 'Recording MP4',

      metric1_val: 'Light & Smooth', metric1_lbl: 'Runs effortlessly with minimal RAM & battery use',
      metric2_val: '8+ Built-in Tools', metric2_lbl: 'Karaoke music, 60 FPS MP4, file shelf, lunar calendar…',
      metric3_val: 'Offline Text Reader', metric3_lbl: 'Extract text from screenshots right on your PC',
      metric4_val: 'Safe & Private', metric4_lbl: 'No admin rights needed, data stays on your device',

      feat_eyebrow: 'HIGHLIGHTS',
      feat_title: 'Every daily utility, nestled neatly at the top edge',
      feat_desc: 'From listening to music, jotting notes, and focus timers to capturing and recording your screen — everything sits right within reach without cluttering your workspace.',

      pv1_l1: 'On a quiet desktop edge', pv1_l2: 'Aurora light gently touches', pv1_trans: 'Ánh sáng cực quang khẽ chạm màn hình', pv1_l3: 'Every melody drifting soft and clear', pv1_recog: 'Aurora Night — NotchNeik OST',
      pv2_annot: 'Vietnamese annotation', pv2_ocr: 'Read text', pv2_mosaic: 'Mosaic', pv2_blur: 'Blur',
      pv3_closed: 'Sun, 27 Dec (19/11 Lunar) · 08:49', pv3_cond: 'Partly Cloudy', pv3_date: '27 Dec', pv3_city: 'Ho Chi Minh City',
      pv4_img: 'Image · 1420×800', pv4_txt: 'Design sync meeting at 3:00 PM',
      pv5_caps: 'Caps Lock on', pv5_connected: 'Connected',
      pv6_search: 'Search settings… (Ctrl+F)', pv6_s1: 'General', pv6_s2: 'Appearance', pv6_s3: 'Mascot', pv6_s4: 'Capture',

      f1_title: 'Music Controls, Karaoke Lyrics & Song Finder',
      f1_desc: 'Control music and video playing on Spotify, YouTube, or any browser. Follow word-synced karaoke lyrics with bilingual translations, auto-sync music video intros, and recognize any song playing around you in a single click.',
      f1_tag_1: 'Karaoke Lyrics', f1_tag_2: 'Bilingual Subs', f1_tag_3: 'Auto MV Sync', f1_tag_shazam: 'Song Recognition',
      f2_title: 'MP4 Screen Recording, Capture & Text Reader',
      f2_desc: 'Record crisp 60 FPS MP4 videos with system audio and microphone, automatically placing finished clips on your Shelf to share right away. When taking screenshots, annotate with Vietnamese text, blur sensitive details, or copy text directly from images offline.',
      f2_tag_1: '60 FPS MP4', f2_tag_2: 'Audio & Mic', f2_tag_3: 'Offline Text Reader', f2_tag_vn: 'Draw & Blur Fast',
      f3_title: 'Quick Widgets & Vietnamese Lunar Calendar',
      f3_desc: 'Glance at Weather, PC usage, Pomodoro timer, water intake, Calendar, and device batteries across two flexible widget slots. Includes the Vietnamese Lunar Calendar across your planner, overview, and closed Notch.',
      f3_tag_lunar: 'Lunar Calendar', f3_tag_2: 'Live Weather', f3_tag_3: '6 Mini-Widgets',
      f4_title: 'Clipboard History, Quick Notes & QR File Share',
      f4_desc: 'Revisit recently copied text and images to drag straight into other apps, or keep important notes and links pinned. Hold in-progress files on the Shelf and beam them to your phone on the same Wi-Fi with one QR scan.',
      f4_tag_1: 'Text & Image History', f4_tag_2: 'QR Phone Share', f4_tag_notes: 'Pinned Notes',
      f5_title: 'Focus Timer, Bluetooth Battery & Clean Indicators',
      f5_desc: 'Stay on track with Pomodoro cycles, daily water reminders, and an intuitive task planner. Check headset, mouse, and wireless controller battery levels alongside sleek volume, brightness, and Caps Lock indicators.',
      f5_tag_1: 'Pomodoro & Water', f5_tag_2: 'Bluetooth Batteries', f5_tag_3: 'Volume & Brightness',
      f6_title: '5 Glass Styles & Adorable Interactive Mascots',
      f6_desc: 'Pick Classic Notch or Floating Pill with 5 sleek glass styles to match any wallpaper. When idle, Bolitas, Neko, Pixel, Kitsune, or Mochi rests right inside the Notch and smiles whenever you pet it.',
      f6_tag_1: '5 Glass Styles', f6_tag_2: '5 Interactive Mascots', f6_tag_3: 'Quick Search Settings',

      sc_eyebrow: 'GESTURES & SHORTCUTS', sc_title: 'Control everything in a single second',
      sc_desc: 'Every gesture and hotkey is intuitive out of the box and customizable inside Settings.',
      sc1_k: 'Hover / Click', sc1_v: 'Expand the control panel from the closed Notch.',
      sc2_k: 'Hover bottom edge', sc2_v: 'Reveal the detached dock (8 tabs, Settings, Pin & REC button).',
      sc3_k: 'Single / Double click', sc3_v: 'Collapse the Notch or pin/unpin it open on empty space.',
      sc4_k: 'Blinking red dot', sc4_v: 'Pause/stop/save MP4 recording while using any other tab.',
      sc5_k: 'Right-click Notch', sc5_v: 'Toggle minimal mode or cycle to the next tab (configurable).',
      sc6_k: 'Left-drag', sc6_v: 'Freely reposition the Notch anywhere on your display.',
      sc7_v: 'Capture screen (hide Notch) — default hotkey.',
      sc8_v: 'Capture screen (include Notch) — default hotkey.',
      sc9_v: 'Quick-search options inside the Settings window.',

      exp_eyebrow: 'EFFORTLESS EXPERIENCE', exp_title: 'Polished in every moment, never in your way',
      exp_desc: 'NotchNeik is crafted to blend into Windows like a built-in feature — always ready when you need it and quietly stepping aside when you focus.',
      exp1_t: 'Auto-hides for movies & games',
      exp1_d: 'Automatically disappears during fullscreen videos, presentations, and games so it never blocks what you are watching.',
      exp2_t: 'Gentle on desktops and laptops',
      exp2_d: 'Starts in an instant and runs smoothly all day without slowing down your PC or draining battery.',
      exp3_t: 'Crisp on every display',
      exp3_d: 'Supports high-DPI displays and multi-monitor setups, and lets you drag the Notch anywhere you prefer.',

      priv_eyebrow: 'PRIVACY FIRST', priv_title: 'Your data always belongs to you',
      p1_t: 'Stored right on your PC:', p1_d: 'tasks, notes, water logs, shelf items, and personal settings stay directly on your computer — never uploaded to the cloud.',
      p2_t: 'No tracking, no Admin rights:', p2_d: 'runs safely as a regular desktop app with zero usage tracking and zero keystroke recording.',
      p3_t: 'Skips passwords automatically:', p3_d: 'clipboard history automatically respects privacy flags and avoids saving passwords copied from password managers.',
      p4_t: 'Connects only when you ask:', p4_d: 'uses the internet only for features you choose, such as fetching lyrics, identifying songs, updating weather, or checking for updates.',
      p5_t: 'Offline text reading & safe sharing:', p5_d: 'image text extraction runs completely on your device. QR file sharing opens only on your local Wi-Fi when turned on and closes the moment you turn it off.',

      dl_eyebrow: 'FREE DOWNLOAD', dl_title: 'Get started in just seconds',
      dl_desc: 'Completely free for Windows 10 and Windows 11. No ads, no complicated installer, and built-in update checks right inside Settings.',
      dl_recommended: 'Recommended', dl_x64_sub: 'Most popular · Intel / AMD',
      dl_x64_title: 'For most Windows PCs',
      dl_x64_note: 'Ideal for the vast majority of modern Windows 10/11 desktops and laptops. Simply download, extract, and launch.',
      dl_btn_x64: 'Download for Windows (64-bit)',
      dl_arm_sub: 'Snapdragon / Surface ARM', dl_arm_badge: 'Battery friendly',
      dl_arm_title: 'For Windows ARM laptops',
      dl_arm_note: 'Tailored for thin-and-light laptops powered by Snapdragon X, Copilot+ PCs, and Surface Pro ARM.',
      dl_btn_arm64: 'Download for Windows ARM',
      qs_title: '3 simple steps to get started',
      qs1_t: 'Download & extract', qs1_d: 'Grab the version for your PC above and extract it into any folder.',
      qs2_t: 'Launch NotchNeik', qs2_d: 'Double-click the app — the Notch appears at the top of your screen immediately, no setup wizard needed.',
      qs3_t: 'Make it yours', qs3_d: 'Pick your favorite glass style, mascot, and turn on start with Windows inside Settings.',
      dl_oss_note: 'NotchNeik is free and open-source software.', dl_oss_link: 'Learn more on GitHub →',
      footer_desc: 'A living, lightweight, all-in-one Notch for Windows 10 & 11. Free and open source.',
      footer_built: 'Crafted for Windows 10 & 11 users',

      // Simulator dynamic text
      sim_shazam_listening: 'Listening…', sim_shazam_found: 'Aurora Night — NotchNeik OST',
      sim_w_weather: 'Weather', sim_w_sys: 'System', sim_w_pomo: 'Pomodoro', sim_w_water: 'Water', sim_w_calendar: 'Calendar', sim_w_devices: 'Devices',
      sim_w_lunar_val: '19/11 Lunar', sim_w_lunar_sub: 'Year of Horse · Solstice', sim_w_cond: 'Partly Cloudy', sim_w_city: 'Ho Chi Minh City', sim_w_date_cal: '27 Dec',
      pomo_focus: 'Focus', pomo_short: 'Short break', pomo_of: 'of',
      water_drink: 'Drink', water_rem: 'Reminders', water_of: 'of',
      shelf_items: 'items', shelf_select: 'Select', shelf_clear: 'Remove all', shelf_sure: 'Sure?', shelf_folder: 'Folder',
      sim_shelf_stop: 'Stop', sim_shelf_qr_cap: 'Scan on phone (same Wi-Fi)', shelf_copied: 'Copied',
      todo_today: 'today', todo_ph: 'Add a task…', todo_cal: 'Calendar',
      todo_1: 'Send weekly report to team', todo_2: 'Check headset battery before meeting', todo_3: 'Send photos to phone via QR',
      dev_charging: 'charging', dev_just_now: 'seen just now', dev_rescan: 'Rescan devices',
      clip_tab_hist: 'Clipboard', clip_tab_notes: 'Notes', clip_clear: 'Clear all', clip_copied: 'Copied',
      clip_img: 'Image · 1420×800', note_ph: 'Note or https:// link...',
      rec_active: 'Recording', rec_paused: 'Paused', rec_pause: 'Pause', rec_resume: 'Resume', rec_stop: 'Stop & save', rec_cancel: 'Discard recording', rec_sub: 'Crisp MP4 video · 60 FPS'
    }
  };

  /* Timed bilingual LRC track for smooth 60 FPS word-sync & vertical scroll */
  const LRC_DURATION = 24.0;
  const LRC_LINES = {
    vi: [
      { start: 0.0, end: 4.0, words: ['Trên', 'đỉnh', 'màn', 'hình', 'tĩnh', 'lặng'], trans: 'Above the quiet desktop edge' },
      { start: 4.0, end: 8.0, words: ['Ánh', 'sáng', 'cực', 'quang', 'khẽ', 'chạm'], trans: 'Aurora light gently touches down' },
      { start: 8.0, end: 12.0, words: ['Từng', 'giai', 'điệu', 'ngân', 'vang', 'dịu', 'dàng'], trans: 'Every melody drifting soft and clear' },
      { start: 12.0, end: 16.0, words: ['Gói', 'trọn', 'tiện', 'ích', 'trong', 'tầm', 'tay'], trans: 'Everyday tools within easy reach' },
      { start: 16.0, end: 20.0, words: ['Kính', 'lỏng', 'trong', 'suốt', 'đầy', 'tinh', 'tế'], trans: 'Liquid glass gleaming softly' },
      { start: 20.0, end: 24.0, words: ['NotchNeik', 'đồng', 'hành', 'mỗi', 'ngày'], trans: 'NotchNeik beside you every day' }
    ],
    en: [
      { start: 0.0, end: 4.0, words: ['Above', 'the', 'quiet', 'desktop', 'edge'], trans: 'Trên đỉnh màn hình tĩnh lặng' },
      { start: 4.0, end: 8.0, words: ['Aurora', 'light', 'gently', 'touches', 'down'], trans: 'Ánh sáng cực quang khẽ chạm' },
      { start: 8.0, end: 12.0, words: ['Every', 'melody', 'drifting', 'soft', 'and', 'clear'], trans: 'Từng giai điệu ngân vang dịu dàng' },
      { start: 12.0, end: 16.0, words: ['Everyday', 'tools', 'within', 'easy', 'reach'], trans: 'Gói trọn tiện ích trong tầm tay' },
      { start: 16.0, end: 20.0, words: ['Liquid', 'glass', 'gleaming', 'so', 'softly'], trans: 'Kính lỏng trong suốt đầy tinh tế' },
      { start: 20.0, end: 24.0, words: ['NotchNeik', 'beside', 'you', 'every', 'day'], trans: 'NotchNeik đồng hành mỗi ngày' }
    ]
  };

  function getLrcLines() {
    const raw = LRC_LINES[state.lang] || LRC_LINES.vi;
    return raw.map((line) => {
      const span = (line.end - line.start) * 0.84;
      const totalChars = line.words.reduce((acc, w) => acc + Math.max(2, w.length), 0);
      let cursor = line.start;
      const wordTimings = line.words.map((text) => {
        const weight = Math.max(2, text.length) / totalChars;
        const dur = span * weight;
        const item = { text, start: cursor, dur };
        cursor += dur;
        return item;
      });
      return { ...line, fullText: line.words.join(' '), wordTimings };
    });
  }

  const LY_OTHER_SCALE = 0.93;
  const LY_OTHER_ALPHA = 0.30;
  const LY_TRANS_WINDOW_S = 0.52;
  const LY_GAP_PX = 8;

  function smoothstep(x) {
    const t = Math.max(0, Math.min(1, x));
    return t * t * (3 - 2 * t);
  }

  /* Simulator State */
  const state = {
    lang: 'vi',
    notchState: 'expanded', // expanded | closed | rest
    shape: 'notch',         // notch | pill
    look: 'classic',        // classic | smoke | frost | liquid | light
    mascot: 'neko',         // bolitas | neko | pixel | kitsune | mochi
    mascotSmile: false,
    pinned: false,
    page: 'music',          // PageKind::ALL + 'recorder'
    lyricsMode: true,
    playing: true,
    songTime: 4.9,
    lastRafMs: 0,
    shownClosedLineIdx: -1,
    shownClosedLang: 'vi',
    mountedLyricsLang: '',
    recogState: 'idle',     // idle | listening | found
    pomoPhase: 'focus',     // focus | short
    pomoSecs: 25 * 60,
    pomoRunning: false,
    waterMl: 1250,
    waterGoal: 2000,
    waterReminders: true,
    waterHours: [0, 0, 0, 0, 0, 0, 0, 250, 0, 250, 250, 0, 0, 250, 250, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    shelfLanOpen: false,
    shelfClearArmed: false,
    shelfCopied: false,
    shelfHover: null,
    shelfItems: [
      { id: 1, name: 'video_quay_man_hinh.mp4', meta: '18.4 MB', folder: false },
      { id: 2, name: 'anh_chup_ghi_chu.png', meta: '1.2 MB', folder: false },
      { id: 3, name: 'Tài liệu dự án', meta: 'folder', folder: true },
      { id: 4, name: 'Ke_hoach_tuan.pdf', meta: '2.4 MB', folder: false }
    ],
    todos: [
      { id: 1, title: null, key: 'todo_1', color: '#62B6FF', done: false, due: '09:30', overdue: false },
      { id: 2, title: null, key: 'todo_2', color: '#4FD9B0', done: true, due: '14:00', overdue: false },
      { id: 3, title: null, key: 'todo_3', color: '#FF7F6E', done: false, due: '26/12', overdue: true }
    ],
    todoDraft: '',
    clipTab: 'history',
    clipCopiedFlash: false,
    noteDraft: '',
    clips: [
      { id: 1, pinned: true, image: true, age: '2m' },
      { id: 2, pinned: false, text: 'Họp nhóm thiết kế lúc 15:00 chiều nay', age: '14m' },
      { id: 3, pinned: false, text: 'https://open.spotify.com', age: '28m' }
    ],
    notes: [
      { id: 1, text: 'Ý tưởng bài thuyết trình thứ Hai' },
      { id: 2, text: 'Mua quà sinh nhật cuối tuần' }
    ],
    dashLeft: 0,
    dashRight: 1,
    cpu: 14, ram: 42, gpu: 19,
    recording: false,
    recPaused: false,
    recSecs: 18
  };

  const $ = (sel) => document.querySelector(sel);
  const $$ = (sel) => Array.from(document.querySelectorAll(sel));
  const t = (k) => (I18N[state.lang] && I18N[state.lang][k] !== undefined) ? I18N[state.lang][k] : (I18N.vi[k] || k);

  function hydrateStaticIcons() {
    $$('[data-icon]').forEach((el) => {
      const name = el.getAttribute('data-icon');
      const sz = Number(el.getAttribute('data-size')) || 14;
      el.innerHTML = iconSvg(name, sz);
    });
  }

  function hydrateBentoVisuals() {
    const qr = $('#bentoQrSlot');
    if (qr) qr.innerHTML = MINI_QR_SVG;

    const strip = $('#bentoMascotStrip');
    if (strip) {
      const list = [
        ['bolitas', 'Bolitas'],
        ['neko', 'Neko'],
        ['pixel', 'Pixel'],
        ['kitsune', 'Kitsune'],
        ['mochi', 'Mochi']
      ];
      strip.innerHTML = list.map(([k, label]) => `
        <div class="pv-m-pill">
          ${mascotFaceSvg(k, false, false, 84, 20)}
          <span>${label}</span>
        </div>
      `).join('');
    }
  }

  function renderDock() {
    const pill = $('#dockPill');
    if (!pill) return;
    const tabsHtml = PAGE_DEFS.map((p) => {
      const active = state.page === p.key;
      const lbl = state.lang === 'vi' ? p.vi : p.en;
      return `
        <button type="button" role="tab" class="dock-tab${active ? ' active' : ''}" data-page="${p.key}" title="${lbl}" aria-selected="${active}">
          <span class="dock-tab-ico">${iconSvg(p.icon, 13)}</span>
          <span class="dock-tab-lbl">${lbl}</span>
        </button>
      `;
    }).join('');
    pill.innerHTML = `${tabsHtml}<span class="dock-divider" aria-hidden="true"></span><button type="button" class="dock-tab" data-action="gear-info" title="${state.lang === 'vi' ? 'Cài đặt' : 'Settings'}">${iconSvg('Gear', 13)}</button>`;

    const recBtn = $('#dockRecBtn');
    if (recBtn) {
      if (state.recording) recBtn.removeAttribute('hidden');
      else recBtn.setAttribute('hidden', '');
    }

    const pinBtn = $('#dockPinBtn');
    const pinIco = $('#dockPinIcon');
    if (pinBtn) pinBtn.classList.toggle('pinned', state.pinned);
    if (pinIco) pinIco.innerHTML = iconSvg(state.pinned ? 'PinFill' : 'Pin', 13);
  }

  function updateClock() {
    const now = new Date();
    const hh = String(now.getHours()).padStart(2, '0');
    const mm = String(now.getMinutes()).padStart(2, '0');
    const dd = String(now.getDate()).padStart(2, '0');
    const mo = String(now.getMonth() + 1).padStart(2, '0');
    const timeStr = `${hh}:${mm}`;
    const dateShort = `${dd}/${mo}`;

    if ($('#nsTime')) $('#nsTime').textContent = timeStr;
    if ($('#nsDate')) $('#nsDate').textContent = dateShort;
    if ($('#taskbarClock')) $('#taskbarClock').textContent = timeStr;
    updateClosedChrome();
  }

  function updateStatusBar() {
    const devSlot = $('#nsDevices');
    const pcSlot = $('#nsPcRing');
    const rightBtn = $('#nsRightAction');
    if (devSlot) {
      devSlot.innerHTML = `
        <span class="bat-ring" title="WH-1000XM5 · 85%">${ringSvg(85, '#30D158', 20, 2.3)}<span class="ring-center-ico">${iconSvg('Headphones', 10)}</span></span>
        <span class="bat-ring" title="MX Master 3S · 64%">${ringSvg(64, '#30D158', 20, 2.3)}<span class="ring-center-ico">${iconSvg('Mouse', 10)}</span></span>
      `;
    }
    if (pcSlot) {
      pcSlot.innerHTML = `<span class="bat-ring" title="PC · 86%">${ringSvg(86, '#30D158', 20, 2.3)}<span class="ring-center-ico">${iconSvg('Bolt', 10)}</span></span>`;
    }
    if (rightBtn) {
      if (state.page === 'music') {
        rightBtn.removeAttribute('hidden');
        rightBtn.dataset.action = 'shazam';
        rightBtn.title = 'Shazam';
        rightBtn.innerHTML = iconSvg('Search', 13);
      } else if (state.page === 'devices') {
        rightBtn.removeAttribute('hidden');
        rightBtn.dataset.action = 'dev-rescan';
        rightBtn.title = t('dev_rescan');
        rightBtn.innerHTML = iconSvg('Reset', 13);
      } else {
        rightBtn.setAttribute('hidden', '');
        rightBtn.removeAttribute('data-action');
      }
    }
  }

  function setClosedCenterText(text, isLyric, animate) {
    const wrap = $('#ncCenterWrap');
    if (!wrap) return;
    const existing = wrap.querySelector('.nc-center-text:not(.nc-fade-out)');
    if (!existing) {
      wrap.innerHTML = `<div class="nc-center-text${isLyric ? ' is-lyric' : ''}">${text}</div>`;
      return;
    }
    if (existing.textContent === text) {
      existing.classList.toggle('is-lyric', isLyric);
      return;
    }
    if (!animate) {
      existing.textContent = text;
      existing.classList.toggle('is-lyric', isLyric);
      return;
    }
    // Smooth vertical crossfade mirroring activities.rs (420ms)
    wrap.querySelectorAll('.nc-fade-out').forEach((el) => el.remove());
    existing.classList.remove('nc-fade-in');
    existing.classList.add('nc-fade-out');
    const next = document.createElement('div');
    next.className = `nc-center-text${isLyric ? ' is-lyric' : ''} nc-fade-in`;
    next.textContent = text;
    wrap.appendChild(next);
    setTimeout(() => { if (existing.parentNode === wrap) existing.remove(); }, 460);
  }

  function getActiveLineIndex(lines, tSec) {
    for (let i = 0; i < lines.length; i++) {
      if (tSec >= lines[i].start && tSec < lines[i].end) return i;
    }
    return 0;
  }

  function updateClosedChrome(forceText = false) {
    const shell = $('#notchShell');
    const left = $('#ncLeftSlot');
    const right = $('#ncRightSlot');
    if (!shell || !left || !right) return;

    if (state.recording) {
      shell.classList.remove('has-lyric');
      left.innerHTML = `<span style="width:8px;height:8px;border-radius:50%;background:${state.recPaused ? '#FFD60A' : '#FF453A'};box-shadow:0 0 8px ${state.recPaused ? '#FFD60A' : '#FF453A'};display:block"></span>`;
      setClosedCenterText(fmtTime(state.recSecs), false, false);
      right.innerHTML = `<span style="color:${state.recPaused ? '#FFD60A' : '#FF453A'};display:flex">${iconSvg('Video', 13)}</span>`;
      state.shownClosedLineIdx = -1;
      return;
    }

    if (state.playing) {
      const lines = getLrcLines();
      const idx = getActiveLineIndex(lines, state.songTime);
      shell.classList.add('has-lyric');
      if (!left.querySelector('.nc-disc')) {
        left.innerHTML = `<span class="nc-disc"></span>`;
      }
      if (!right.querySelector('.eq-bars-5') || right.querySelector('.eq-bars-5.paused')) {
        right.innerHTML = `<span class="eq-bars-5"><i></i><i></i><i></i><i></i><i></i></span>`;
      }
      const changed = idx !== state.shownClosedLineIdx || state.shownClosedLang !== state.lang;
      if (changed || forceText) {
        setClosedCenterText(lines[idx].fullText, true, state.shownClosedLineIdx !== -1 && state.shownClosedLang === state.lang && !forceText);
        state.shownClosedLineIdx = idx;
        state.shownClosedLang = state.lang;
      }
    } else {
      shell.classList.remove('has-lyric');
      left.innerHTML = `<span class="bat-ring">${ringSvg(86, '#30D158', 20, 2.3)}<span class="ring-center-ico">${iconSvg('Bolt', 10)}</span></span>`;
      setClosedCenterText(`${$('#nsDate')?.textContent || '27/12'} (19/11 ÂL) · ${$('#nsTime')?.textContent || '08:49'}`, false, false);
      right.innerHTML = `<span class="eq-bars-5 paused"><i></i><i></i><i></i><i></i><i></i></span>`;
      state.shownClosedLineIdx = -1;
    }
  }

  function renderRecogStrip() {
    const wrap = $('#neRecogWrap');
    if (!wrap) return;
    if (state.page !== 'music' || state.recogState === 'idle') {
      wrap.setAttribute('hidden', '');
      wrap.innerHTML = '';
      return;
    }
    wrap.removeAttribute('hidden');
    wrap.innerHTML = `
      <div class="pg-recog-strip">
        <span class="pg-recog-dot"></span>
        <span>${state.recogState === 'listening' ? t('sim_shazam_listening') : t('sim_shazam_found')}</span>
        <span class="spacer"></span>
        ${state.recogState === 'found' ? `<button type="button" class="n-pill-btn sq sm" style="height:18px;width:18px">${iconSvg('Copy', 10)}</button>` : ''}
        <button type="button" class="n-pill-btn sq sm" style="height:18px;width:18px" data-action="dismiss-recog">${iconSvg('Close', 10)}</button>
      </div>
    `;
  }

  function mountLyricsDom(force = false) {
    const list = $('#lyricsList');
    if (!list) return;
    if (!force && state.mountedLyricsLang === state.lang && list.children.length > 0) return;
    state.mountedLyricsLang = state.lang;
    const lines = getLrcLines();
    list.innerHTML = lines.map((line, i) => `
      <div class="ly-row" data-ly-idx="${i}" data-start="${line.start}">
        <div class="ly-main">${line.wordTimings.map((w) => `<span class="ly-word">${w.text}</span>`).join('')}</div>
        <div class="ly-trans">${line.trans}</div>
      </div>
    `).join('');
    updateLyricsFrame();
  }

  function updateLyricsFrame() {
    const col = $('#neLyricsCol');
    const list = $('#lyricsList');
    if (!col || !list || col.hasAttribute('hidden')) return;
    const rowEls = Array.from(list.querySelectorAll('.ly-row'));
    if (!rowEls.length) return;

    const lines = getLrcLines();
    const tSec = state.songTime;
    const cur = getActiveLineIndex(lines, tSec);
    const curLine = lines[cur];
    const nextLine = lines[(cur + 1) % lines.length];

    // Smooth vertical transition in the final LY_TRANS_WINDOW_S of the current line
    let p = 0;
    const timeLeft = curLine.end - tSec;
    if (cur < lines.length - 1 && timeLeft < LY_TRANS_WINDOW_S) {
      p = smoothstep(1 - timeLeft / LY_TRANS_WINDOW_S);
    }

    const heights = rowEls.map((el) => el.offsetHeight || 38);
    const centers = [];
    let acc = 0;
    for (let i = 0; i < heights.length; i++) {
      centers.push(acc + heights[i] / 2);
      acc += heights[i] + LY_GAP_PX;
    }

    const nextIdx = Math.min(cur + 1, heights.length - 1);
    const anchor = centers[cur] + (centers[nextIdx] - centers[cur]) * p;

    rowEls.forEach((el, i) => {
      const h = heights[i];
      const y = centers[i] - anchor - h / 2;
      let scale = LY_OTHER_SCALE;
      let alpha = LY_OTHER_ALPHA;
      if (i === cur) {
        scale = 1 + (LY_OTHER_SCALE - 1) * p;
        alpha = 1 + (LY_OTHER_ALPHA - 1) * p;
      } else if (i === cur + 1 && p > 0) {
        scale = LY_OTHER_SCALE + (1 - LY_OTHER_SCALE) * p;
        alpha = LY_OTHER_ALPHA + (1 - LY_OTHER_ALPHA) * p;
      }
      el.style.transform = `translate3d(0, ${y.toFixed(2)}px, 0) scale(${scale.toFixed(4)})`;
      el.style.opacity = alpha.toFixed(3);
      el.classList.toggle('is-active', i === cur);

      if (i === cur) {
        const wEls = el.querySelectorAll('.ly-word');
        const timings = curLine.wordTimings;
        wEls.forEach((wEl, wi) => {
          const wt = timings[wi];
          const wf = Math.max(0, Math.min(1, (tSec - wt.start) / wt.dur));
          wEl.style.setProperty('--wf', `${(wf * 100).toFixed(1)}%`);
          const isSinging = wf > 0 && wf < 1;
          const lift = isSinging ? -Math.sin(wf * Math.PI) * 1.4 : 0;
          wEl.style.setProperty('--ly-lift', `${lift.toFixed(2)}px`);
        });
      }
    });

    // Keep reference to avoid unused lint
    void nextLine;
  }

  function updateNotchChrome() {
    const shell = $('#notchShell');
    if (!shell) return;
    const isSplitLyrics = state.notchState === 'expanded' && state.page === 'music' && state.lyricsMode;
    shell.classList.toggle('is-expanded', state.notchState === 'expanded');
    shell.classList.toggle('is-closed', state.notchState === 'closed');
    shell.classList.toggle('is-rest', state.notchState === 'rest');
    shell.classList.toggle('shape-notch', state.shape === 'notch');
    shell.classList.toggle('shape-pill', state.shape === 'pill');
    shell.classList.toggle('is-lyrics-mode', isSplitLyrics);

    ['classic', 'smoke', 'frost', 'liquid', 'light'].forEach((lk) => {
      shell.classList.toggle(`look-${lk}`, state.look === lk);
    });

    const div = $('#neLyricsDivider');
    const col = $('#neLyricsCol');
    if (div && col) {
      if (isSplitLyrics) {
        div.removeAttribute('hidden');
        col.removeAttribute('hidden');
        mountLyricsDom();
        requestAnimationFrame(updateLyricsFrame);
      } else {
        div.setAttribute('hidden', '');
        col.setAttribute('hidden', '');
      }
    }

    const dockRow = $('#detachedDockRow');
    if (dockRow) dockRow.classList.toggle('visible', state.notchState === 'expanded');

    const mascotFace = $('#restMascotFace');
    if (mascotFace) {
      mascotFace.innerHTML = mascotFaceSvg(state.mascot, state.mascotSmile, state.look === 'light', 150, 30);
    }

    // Sync toolbar buttons
    $$('[data-state]').forEach((b) => b.classList.toggle('active', b.dataset.state === state.notchState));
    $$('[data-shape]').forEach((b) => b.classList.toggle('active', b.dataset.shape === state.shape));
    $$('[data-look]').forEach((b) => b.classList.toggle('active', b.dataset.look === state.look));
    $$('[data-mascot]').forEach((b) => b.classList.toggle('active', b.dataset.mascot === state.mascot));
    const recToggle = $('#simRecToggle');
    if (recToggle) recToggle.classList.toggle('active', state.recording);

    updateStatusBar();
    renderRecogStrip();
    renderDock();
    updateClosedChrome();
  }

  function fmtTime(secs) {
    const m = Math.floor(secs / 60);
    const s = secs % 60;
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  }

  function fmtLiters(ml) {
    const val = (ml / 1000).toFixed(2).replace(/\.?0+$/, '');
    return state.lang === 'vi' ? `${val.replace('.', ',')} L` : `${val} L`;
  }

  function renderMiniWidget(idx, slot) {
    const widgets = [
      { id: 'weather', icon: 'Cloud', color: '#38BDF8', title: t('sim_w_weather') },
      { id: 'telemetry', icon: 'Activity', color: '#22D3EE', title: t('sim_w_sys') },
      { id: 'pomodoro', icon: 'Timer', color: '#FF7A59', title: t('sim_w_pomo') },
      { id: 'water', icon: 'Drop', color: '#4AB3FF', title: t('sim_w_water') },
      { id: 'calendar', icon: 'Calendar', color: '#A855F7', title: t('sim_w_calendar') },
      { id: 'devices', icon: 'Battery', color: '#30D158', title: t('sim_w_devices') }
    ];
    const w = widgets[idx % 6];
    let inner = '';
    if (w.id === 'weather') {
      inner = `<div style="display:flex;align-items:center;gap:10px">
        <strong style="font-size:1.7rem;line-height:1">28°</strong>
        <div><div style="font-size:0.74rem;font-weight:600;color:#38BDF8">${t('sim_w_cond')}</div><div style="font-size:0.66rem;color:var(--n-dim)">H:32°  L:24°</div></div>
      </div>
      <div style="font-size:0.68rem;color:var(--n-dim);margin-top:4px">${t('sim_w_city')}</div>`;
    } else if (w.id === 'telemetry') {
      inner = `
        <div class="pg-bar-row"><span class="lbl">CPU</span><div class="track"><div class="fill" style="width:${state.cpu}%;background:#22D3EE"></div></div><span class="val">${state.cpu}%</span></div>
        <div class="pg-bar-row"><span class="lbl">RAM</span><div class="track"><div class="fill" style="width:${state.ram}%;background:#A855F7"></div></div><span class="val">${state.ram}%</span></div>
        <div class="pg-bar-row"><span class="lbl">GPU</span><div class="track"><div class="fill" style="width:${state.gpu}%;background:#FF9F0A"></div></div><span class="val">${state.gpu}%</span></div>
        <div style="font-size:0.64rem;color:var(--n-dim)">↓ 1.4 MB/s   ↑ 120 KB/s</div>`;
    } else if (w.id === 'pomodoro') {
      inner = `<div style="display:flex;align-items:center;gap:10px">
        <div style="position:relative;width:38px;height:38px;flex-shrink:0">${ringSvg(68, '#FF7A59', 38, 3.5)}</div>
        <div><div style="font-size:1.25rem;font-weight:700;font-variant-numeric:tabular-nums">${fmtTime(state.pomoSecs)}</div><div style="font-size:0.68rem;color:var(--n-dim)">${t(state.pomoPhase === 'short' ? 'pomo_short' : 'pomo_focus')}</div></div>
      </div>`;
    } else if (w.id === 'water') {
      const pct = Math.min(100, Math.round((state.waterMl / state.waterGoal) * 100));
      inner = `<div style="font-size:1.3rem;font-weight:700">${fmtLiters(state.waterMl)}</div>
        <div style="font-size:0.68rem;color:var(--n-dim);margin-bottom:5px">${t('water_of')} ${fmtLiters(state.waterGoal)} · ${pct}%</div>
        <div class="pg-w-bar" style="margin:0"><div class="pg-w-fill" style="width:${pct}%"></div></div>`;
    } else if (w.id === 'calendar') {
      inner = `<div style="font-size:1.05rem;font-weight:700">${t('sim_w_date_cal')}</div>
        <div style="display:inline-block;margin:3px 0;padding:1px 7px;border-radius:99px;background:rgba(168,85,247,0.22);color:#E9D5FF;font-size:0.68rem;font-weight:600">${t('sim_w_lunar_val')}</div>
        <div style="font-size:0.66rem;color:var(--n-dim)">${t('sim_w_lunar_sub')}</div>`;
    } else {
      inner = `<div style="display:flex;flex-direction:column;gap:4px;font-size:0.72rem">
        <div style="display:flex;justify-content:space-between"><span>Xbox Controller</span><strong style="color:#FF453A">18%</strong></div>
        <div style="display:flex;justify-content:space-between"><span>MX Master 3S</span><strong style="color:#30D158">64%</strong></div>
        <div style="display:flex;justify-content:space-between"><span>WH-1000XM5</span><strong style="color:#30D158">85%</strong></div>
      </div>`;
    }

    const dots = [0, 1, 2, 3, 4, 5].map((i) => `<i class="${i === idx % 6 ? 'on' : ''}" style="${i === idx % 6 ? `background:${w.color}` : ''}"></i>`).join('');
    return `
      <div class="pg-dash-card">
        <div class="pg-dc-hdr">
          <span style="color:${w.color};display:flex">${iconSvg(w.icon, 12)}</span>
          <span>${w.title}</span>
          <span class="spacer"></span>
          <button type="button" class="pg-dc-nav" data-action="dash-prev" data-slot="${slot}" aria-label="Previous">${iconSvg('ChevronLeft', 11)}</button>
          <button type="button" class="pg-dc-nav" data-action="dash-next" data-slot="${slot}" aria-label="Next">${iconSvg('ChevronRight', 11)}</button>
        </div>
        <div class="pg-dc-body">${inner}</div>
        <div class="pg-dc-dots">${dots}</div>
      </div>
    `;
  }

  function renderPage() {
    const body = $('#notchPageBody');
    if (!body) return;

    switch (state.page) {
      case 'music': {
        const pct = ((state.songTime / LRC_DURATION) * 100).toFixed(2);
        const rem = Math.max(0, LRC_DURATION - state.songTime);
        body.innerHTML = `
          <div class="pg-music-left">
            <div class="pg-music-top">
              <div class="pg-art${state.playing ? '' : ' paused'}"></div>
              <div class="pg-m-meta">
                <div class="pg-m-title-row">
                  <span class="pg-m-title">Aurora Night</span>
                  <span class="eq-bars-5${state.playing ? '' : ' paused'}" style="color:#22D3EE"><i></i><i></i><i></i><i></i><i></i></span>
                </div>
                <div class="pg-m-artist">NotchNeik - Single</div>
              </div>
            </div>
            <div class="pg-prog-row">
              <span id="musicElapsed">${fmtTime(Math.floor(state.songTime))}</span>
              <div class="pg-track" id="musicSeekTrack" role="slider" aria-label="Seek"><div class="pg-track-fill" id="musicProgFill" style="width:${pct}%"></div></div>
              <span id="musicRemain">-${fmtTime(Math.ceil(rem))}</span>
            </div>
            <div class="pg-controls">
              <div class="pg-ctrl-grp">
                <button type="button" class="n-pill-btn sq sm" title="Open player">${iconSvg('Open', 12)}</button>
                <button type="button" class="n-pill-btn sq sm${state.lyricsMode ? ' accent-cyan' : ''}" data-action="toggle-lyrics" title="Lyrics">${iconSvg('Lyrics', 12)}</button>
              </div>
              <div class="pg-ctrl-grp">
                <button type="button" class="n-pill-btn sq sm" data-action="prev-line">${iconSvg('Prev', 12)}</button>
                <button type="button" class="n-pill-btn sm pg-play-pill primary-blue" data-action="toggle-play">${iconSvg(state.playing ? 'Pause' : 'Play', 13)}</button>
                <button type="button" class="n-pill-btn sq sm" data-action="next-line">${iconSvg('Next', 12)}</button>
              </div>
              <div class="pg-vol-wrap">
                <button type="button" class="n-pill-btn sq sm">${iconSvg('Volume', 12)}</button>
                ${state.lyricsMode ? '' : '<div class="pg-vol-slider"><i></i></div>'}
              </div>
            </div>
          </div>
        `;
        break;
      }

      case 'pomodoro': {
        const isBreak = state.pomoPhase === 'short';
        const col = isBreak ? '#5ED6A0' : '#FF7A59';
        const total = isBreak ? 5 * 60 : 25 * 60;
        const pct = Math.max(4, Math.round(((total - state.pomoSecs) / total) * 100));
        body.innerHTML = `
          <div class="pg-pomo">
            <div class="pg-pomo-top">
              <div class="pg-pomo-ring" id="pomoRingWrap">
                ${ringSvg(pct, col, 72, 6)}
                <span class="ring-center-ico" style="color:${col}">${iconSvg(isBreak ? 'Coffee' : 'Timer', 24)}</span>
              </div>
              <div class="pg-pomo-mid">
                <div class="pg-pomo-time">${fmtTime(state.pomoSecs)}</div>
                <div class="pg-pomo-lbl">${isBreak ? t('pomo_short') : `${t('pomo_focus')} · 1 ${t('pomo_of')} 4`}</div>
              </div>
              <div class="pg-pomo-adj">
                <button type="button" class="n-pill-btn sq" data-action="pomo-minus">${iconSvg('Minus', 13)}</button>
                <button type="button" class="n-pill-btn sq" data-action="pomo-plus">${iconSvg('Plus', 13)}</button>
                <button type="button" class="n-pill-btn sq" data-action="pomo-reset">${iconSvg('Reset', 14)}</button>
              </div>
            </div>
            <div class="pg-pomo-btns">
              <button type="button" class="n-pill-btn${isBreak ? ' primary-break' : ''}" data-action="pomo-phase-short">${t('pomo_short')}</button>
              <button type="button" class="n-pill-btn ${isBreak ? 'primary-break' : 'primary-focus'}" data-action="pomo-toggle">${iconSvg(state.pomoRunning ? 'Pause' : 'Play', 13)}</button>
              <button type="button" class="n-pill-btn${!isBreak ? ' primary-focus' : ''}" data-action="pomo-phase-focus">${t('pomo_focus')}</button>
            </div>
          </div>
        `;
        break;
      }

      case 'water': {
        const pct = Math.min(100, Math.round((state.waterMl / state.waterGoal) * 100));
        const nowH = new Date().getHours();
        const maxH = Math.max(500, ...state.waterHours);
        const barsHtml = state.waterHours.map((v, h) => {
          const bh = v === 0 ? 3 : Math.max(6, Math.round((v / maxH) * 72));
          const cls = v === 0 ? '' : (h === nowH ? 'now' : 'past');
          return `<i class="${cls}" style="height:${bh}px"></i>`;
        }).join('');
        body.innerHTML = `
          <div class="pg-water">
            <div>
              <div class="pg-w-amt">${fmtLiters(state.waterMl)}</div>
              <div class="pg-w-goal">${t('water_of')} ${fmtLiters(state.waterGoal)} · ${pct}%</div>
              <div class="pg-w-bar"><div class="pg-w-fill" style="width:${pct}%"></div></div>
              <div class="pg-w-actions">
                <button type="button" class="n-pill-btn primary-water sm" data-action="water-add">${iconSvg('Drop', 12)} ${t('water_drink')}</button>
                <button type="button" class="n-pill-btn sq sm" data-action="water-sub">${iconSvg('Minus', 12)}</button>
                <div class="pg-w-rem">
                  <span>${t('water_rem')}</span>
                  <button type="button" class="pg-switch${state.waterReminders ? ' on' : ''}" data-action="water-rem" aria-label="Reminders"><i></i></button>
                </div>
              </div>
            </div>
            <div class="pg-w-chart-card">
              <div class="pg-w-bars">${barsHtml}</div>
              <div class="pg-w-ticks"><span>0</span><span>6</span><span>12</span><span>18</span></div>
            </div>
          </div>
        `;
        break;
      }

      case 'shelf': {
        if (state.shelfLanOpen) {
          body.innerHTML = `
            <div class="pg-shelf">
              <div class="pg-top-row">
                <span style="font-size:0.84rem;font-weight:700;color:#22D3EE">LAN Drop</span>
                <button type="button" class="n-pill-btn sm accent-red" data-action="shelf-lan">${t('sim_shelf_stop')}</button>
              </div>
              <div class="pg-landrop">
                <div class="pg-qr-card">${MINI_QR_SVG}</div>
                <div class="pg-lan-right">
                  <div style="font-size:0.78rem">${t('sim_shelf_qr_cap')}</div>
                  <button type="button" class="pg-lan-url-btn" data-action="shelf-copy-url">
                    ${state.shelfCopied ? t('shelf_copied') : 'http://192.168.1.24:54321'}
                  </button>
                </div>
              </div>
            </div>
          `;
        } else {
          const hoveredItem = state.shelfItems.find((x) => x.id === state.shelfHover);
          const countTxt = hoveredItem
            ? `${hoveredItem.name} · ${hoveredItem.folder ? t('shelf_folder') : hoveredItem.meta}`
            : `${state.shelfItems.length} ${t('shelf_items')}`;
          body.innerHTML = `
            <div class="pg-shelf">
              <div class="pg-top-row">
                <span class="pg-count">${countTxt}</span>
                <div class="pg-ctrl-grp">
                  <button type="button" class="n-pill-btn sm accent-cyan" data-action="shelf-lan">LAN QR</button>
                  <button type="button" class="n-pill-btn sm">${t('shelf_select')}</button>
                  <button type="button" class="n-pill-btn sm${state.shelfClearArmed ? ' accent-red' : ''}" data-action="shelf-clear">${state.shelfClearArmed ? t('shelf_sure') : t('shelf_clear')}</button>
                </div>
              </div>
              <div class="pg-shelf-strip">
                ${state.shelfItems.map((it) => `
                  <div class="pg-s-card" data-shelf-id="${it.id}">
                    <div class="pg-s-thumb">${iconSvg(it.folder ? 'Folder' : 'File', 22)}</div>
                    <div class="pg-s-name">${it.name}</div>
                    <div class="pg-s-meta">${it.folder ? t('shelf_folder') : it.meta}</div>
                  </div>
                `).join('')}
              </div>
            </div>
          `;
        }
        break;
      }

      case 'todo': {
        const doneCount = state.todos.filter((x) => x.done).length;
        body.innerHTML = `
          <div class="pg-todo">
            <div class="pg-todo-top">
              <span class="pg-todo-cnt">${doneCount}/${state.todos.length} ${t('todo_today')}</span>
              <input type="text" class="pg-todo-input" id="simTodoInput" value="${state.todoDraft}" placeholder="${t('todo_ph')}">
              <button type="button" class="n-pill-btn sm">${iconSvg('Expand', 12)} ${t('todo_cal')}</button>
            </div>
            <div class="pg-todo-rows">
              ${state.todos.slice(0, 3).map((item) => `
                <div class="pg-todo-row${item.done ? ' done' : ''}" data-action="todo-toggle" data-todo-id="${item.id}">
                  <span style="color:${item.color};display:flex">${iconSvg(item.done ? 'CheckCircle' : 'Circle', 15)}</span>
                  <span class="pg-todo-txt">${item.title || t(item.key)}</span>
                  <span class="pg-todo-due${item.overdue && !item.done ? ' overdue' : ''}">${item.due}</span>
                </div>
              `).join('')}
            </div>
          </div>
        `;
        const inp = $('#simTodoInput');
        if (inp) {
          inp.addEventListener('input', (e) => { state.todoDraft = e.target.value; });
          inp.addEventListener('keydown', (e) => {
            if (e.key === 'Enter' && state.todoDraft.trim()) {
              state.todos.unshift({
                id: Date.now(), title: state.todoDraft.trim(), key: null,
                color: '#A78BFA', done: false, due: '16:00', overdue: false
              });
              state.todoDraft = '';
              renderPage();
            }
          });
        }
        break;
      }

      case 'devices': {
        // Exact devices.rs sorting: LOW battery first!
        body.innerHTML = `
          <div class="pg-dev-list">
            <div class="pg-dev-row">
              ${iconSvg('Gamepad', 16)}
              <span class="pg-dev-name">Xbox Wireless Controller</span>
              <span class="pg-dev-status"></span>
              <span class="bat-ring">${ringSvg(18, '#FF453A', 18, 2.5)}</span>
              <span class="pg-dev-pct" style="color:#FF453A">18%</span>
            </div>
            <div class="pg-dev-row">
              ${iconSvg('Mouse', 16)}
              <span class="pg-dev-name">MX Master 3S</span>
              <span class="pg-dev-status">${t('dev_just_now')}</span>
              <span class="bat-ring">${ringSvg(64, '#30D158', 18, 2.5)}</span>
              <span class="pg-dev-pct">64%</span>
            </div>
            <div class="pg-dev-row">
              ${iconSvg('Headphones', 16)}
              <span class="pg-dev-name">WH-1000XM5</span>
              <span class="pg-dev-status">${t('dev_charging')}</span>
              <span class="bat-ring">${ringSvg(85, '#30D158', 20, 2.3)}<span class="ring-center-ico">${iconSvg('Bolt', 10)}</span></span>
              <span class="pg-dev-pct">85%</span>
            </div>
          </div>
        `;
        break;
      }

      case 'clipboard': {
        body.innerHTML = `
          <div class="pg-clip">
            <div class="pg-top-row">
              <div class="pg-seg-dual">
                <button type="button" class="${state.clipTab === 'history' ? 'on-hist' : ''}" data-action="clip-tab" data-tab="history">${t('clip_tab_hist')}</button>
                <button type="button" class="${state.clipTab === 'notes' ? 'on-notes' : ''}" data-action="clip-tab" data-tab="notes">${t('clip_tab_notes')}</button>
              </div>
              <div class="pg-ctrl-grp">
                <span style="font-size:0.72rem;color:${state.clipCopiedFlash ? '#0A84FF' : 'var(--n-dim)'}">${state.clipCopiedFlash ? t('clip_copied') : `${state.clipTab === 'history' ? state.clips.length : state.notes.length}`}</span>
                ${state.clipTab === 'history' ? `<button type="button" class="n-pill-btn sm">${t('clip_clear')}</button>` : ''}
              </div>
            </div>
            ${state.clipTab === 'history' ? `
              <div class="pg-clip-rows">
                ${state.clips.map((c) => `
                  <div class="pg-clip-row" data-action="clip-copy">
                    <span style="color:${c.pinned ? '#0A84FF' : 'var(--n-dim)'};display:flex">${iconSvg(c.pinned ? 'PinFill' : 'Pin', 12)}</span>
                    ${c.image ? `<span class="pg-clip-thumb"></span><span class="pg-clip-txt">${t('clip_img')}</span>` : `<span class="pg-clip-txt">${c.text}</span>`}
                    <span class="pg-clip-age">${c.age}</span>
                  </div>
                `).join('')}
              </div>
            ` : `
              <div style="display:flex;gap:6px">
                <input type="text" class="pg-todo-input" id="simNoteInput" value="${state.noteDraft}" placeholder="${t('note_ph')}">
                <button type="button" class="n-pill-btn sq sm accent-cyan" data-action="note-add">${iconSvg('Plus', 13)}</button>
              </div>
              <div class="pg-clip-rows">
                ${state.notes.slice(0, 2).map((n) => `
                  <div class="pg-clip-row" data-action="clip-copy">
                    <span style="color:#22D3EE;display:flex">${iconSvg('PinFill', 12)}</span>
                    <span class="pg-clip-txt">${n.text}</span>
                  </div>
                `).join('')}
              </div>
            `}
          </div>
        `;
        const ninp = $('#simNoteInput');
        if (ninp) {
          ninp.addEventListener('input', (e) => { state.noteDraft = e.target.value; });
          ninp.addEventListener('keydown', (e) => {
            if (e.key === 'Enter' && state.noteDraft.trim()) {
              state.notes.unshift({ id: Date.now(), text: state.noteDraft.trim() });
              state.noteDraft = '';
              renderPage();
            }
          });
        }
        break;
      }

      case 'dashboard': {
        body.innerHTML = `<div class="pg-dash-grid">${renderMiniWidget(state.dashLeft, 0)}${renderMiniWidget(state.dashRight, 1)}</div>`;
        break;
      }

      case 'recorder': {
        body.innerHTML = `
          <div class="pg-rec">
            <div>
              <div class="pg-rec-status${state.recPaused ? ' paused' : ''}">
                <span class="pg-rec-dot"></span>
                <span>${state.recPaused ? t('rec_paused') : t('rec_active')}</span>
              </div>
              <div class="pg-rec-time">${fmtTime(state.recSecs)}</div>
              <div class="pg-rec-sub">${t('rec_sub')}</div>
            </div>
            <div class="pg-rec-btns">
              <div class="pg-rec-row1">
                <button type="button" class="n-pill-btn ${state.recPaused ? 'primary-green' : ''}" data-action="rec-pause">${iconSvg(state.recPaused ? 'Play' : 'Pause', 13)} ${state.recPaused ? t('rec_resume') : t('rec_pause')}</button>
                <button type="button" class="n-pill-btn primary-red" data-action="rec-stop">${iconSvg('Square', 12)} ${t('rec_stop')}</button>
              </div>
              <button type="button" class="n-pill-btn" data-action="rec-cancel">${iconSvg('Close', 12)} ${t('rec_cancel')}</button>
            </div>
          </div>
        `;
        break;
      }
    }
  }

  function applyI18n() {
    document.documentElement.lang = state.lang;
    document.title = t('page_title');
    $$('[data-i18n]').forEach((el) => {
      const val = t(el.getAttribute('data-i18n'));
      if (val.includes('<')) el.innerHTML = val;
      else el.textContent = val;
    });
    $$('.lang-opt').forEach((opt) => opt.classList.toggle('active', opt.getAttribute('data-lang') === state.lang));
    updateNotchChrome();
    if (state.page === 'music' && state.lyricsMode) mountLyricsDom(true);
    updateClosedChrome(true);
    renderPage();
  }

  function bindEvents() {
    $('#langToggle')?.addEventListener('click', () => {
      state.lang = state.lang === 'vi' ? 'en' : 'vi';
      applyI18n();
    });

    const menuBtn = $('#mobileMenuBtn');
    const mobileNav = $('#mobileNav');
    if (menuBtn && mobileNav) {
      menuBtn.addEventListener('click', () => {
        const hid = mobileNav.hasAttribute('hidden');
        if (hid) { mobileNav.removeAttribute('hidden'); menuBtn.setAttribute('aria-expanded', 'true'); }
        else { mobileNav.setAttribute('hidden', ''); menuBtn.setAttribute('aria-expanded', 'false'); }
      });
      mobileNav.querySelectorAll('a').forEach((a) => a.addEventListener('click', () => {
        mobileNav.setAttribute('hidden', ''); menuBtn.setAttribute('aria-expanded', 'false');
      }));
    }

    // Toolbar controls
    $$('[data-state]').forEach((b) => b.addEventListener('click', () => {
      state.notchState = b.dataset.state;
      updateNotchChrome();
      renderPage();
    }));
    $$('[data-shape]').forEach((b) => b.addEventListener('click', () => {
      state.shape = b.dataset.shape;
      updateNotchChrome();
    }));
    $$('[data-look]').forEach((b) => b.addEventListener('click', () => {
      state.look = b.dataset.look;
      updateNotchChrome();
    }));
    $$('[data-mascot]').forEach((b) => b.addEventListener('click', () => {
      state.mascot = b.dataset.mascot;
      state.notchState = 'rest'; // Show real resting mascot immediately!
      updateNotchChrome();
    }));

    $('#simRecToggle')?.addEventListener('click', () => {
      state.recording = !state.recording;
      state.recPaused = false;
      if (state.recording) {
        state.recSecs = 18;
        if (state.notchState === 'expanded') state.page = 'recorder';
      } else if (state.page === 'recorder') {
        state.page = 'music';
      }
      updateNotchChrome();
      renderPage();
    });

    // Click closed notch to expand
    $('#notchClosedBar')?.addEventListener('click', () => {
      state.notchState = 'expanded';
      updateNotchChrome();
      renderPage();
    });

    // Click resting mascot to smile & bounce (mascot.rs pose.smile)
    $('#notchRestView')?.addEventListener('click', () => {
      state.mascotSmile = true;
      updateNotchChrome();
      const v = $('#notchRestView');
      if (v) { v.classList.remove('is-petted'); void v.offsetWidth; v.classList.add('is-petted'); }
      setTimeout(() => { state.mascotSmile = false; updateNotchChrome(); }, 900);
    });

    // Detached dock clicks
    $('#dockPill')?.addEventListener('click', (e) => {
      const tab = e.target.closest('[data-page]');
      if (tab) {
        state.page = tab.dataset.page;
        state.notchState = 'expanded';
        updateNotchChrome();
        renderPage();
      }
    });
    $('#dockPinBtn')?.addEventListener('click', () => {
      state.pinned = !state.pinned;
      updateNotchChrome();
    });
    $('#dockRecBtn')?.addEventListener('click', () => {
      state.page = state.page === 'recorder' ? 'music' : 'recorder';
      state.notchState = 'expanded';
      updateNotchChrome();
      renderPage();
    });

    // Status bar right action button (Shazam on Music, Rescan on Devices)
    $('#nsRightAction')?.addEventListener('click', () => {
      const act = $('#nsRightAction')?.dataset.action;
      if (act === 'shazam') {
        state.recogState = 'listening';
        renderRecogStrip();
        setTimeout(() => {
          if (state.recogState === 'listening') { state.recogState = 'found'; renderRecogStrip(); }
        }, 1100);
      } else if (act === 'dev-rescan' && state.page === 'devices') {
        renderPage();
      }
    });

    // Recognize strip dismiss
    $('#neRecogWrap')?.addEventListener('click', (e) => {
      if (e.target.closest('[data-action="dismiss-recog"]')) {
        state.recogState = 'idle';
        renderRecogStrip();
      }
    });

    // Click any LRC line to seek directly (mirrors lyrics.rs)
    $('#lyricsList')?.addEventListener('click', (e) => {
      const row = e.target.closest('[data-start]');
      if (row) {
        state.songTime = Number(row.dataset.start) || 0;
        updateLyricsFrame();
        updateClosedChrome();
      }
    });

    // Delegated page interactions
    const body = $('#notchPageBody');
    if (body) {
      body.addEventListener('mouseover', (e) => {
        const card = e.target.closest('[data-shelf-id]');
        if (card && state.page === 'shelf' && !state.shelfLanOpen) {
          const id = Number(card.dataset.shelfId);
          if (state.shelfHover !== id) { state.shelfHover = id; renderPage(); }
        }
      });
      body.addEventListener('mouseleave', () => {
        if (state.shelfHover !== null && state.page === 'shelf') { state.shelfHover = null; renderPage(); }
      });
      body.addEventListener('click', (e) => {
        const seekTrack = e.target.closest('#musicSeekTrack');
        if (seekTrack) {
          const rect = seekTrack.getBoundingClientRect();
          const f = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
          state.songTime = f * LRC_DURATION;
          updateLyricsFrame();
          updateClosedChrome();
          return;
        }
        const el = e.target.closest('[data-action]');
        if (!el) return;
        const a = el.dataset.action;
        if (a === 'toggle-play') { state.playing = !state.playing; updateClosedChrome(); renderPage(); }
        else if (a === 'toggle-lyrics') { state.lyricsMode = !state.lyricsMode; updateNotchChrome(); renderPage(); }
        else if (a === 'prev-line') {
          state.songTime = (Math.floor(state.songTime / 4) * 4 - 4 + LRC_DURATION) % LRC_DURATION;
          updateLyricsFrame(); updateClosedChrome();
        }
        else if (a === 'next-line') {
          state.songTime = (Math.floor(state.songTime / 4) * 4 + 4) % LRC_DURATION;
          updateLyricsFrame(); updateClosedChrome();
        }
        else if (a === 'pomo-toggle') { state.pomoRunning = !state.pomoRunning; renderPage(); }
        else if (a === 'pomo-reset') { state.pomoRunning = false; state.pomoSecs = state.pomoPhase === 'short' ? 5 * 60 : 25 * 60; renderPage(); }
        else if (a === 'pomo-minus') { state.pomoSecs = Math.max(60, state.pomoSecs - 60); renderPage(); }
        else if (a === 'pomo-plus') { state.pomoSecs = Math.min(90 * 60, state.pomoSecs + 60); renderPage(); }
        else if (a === 'pomo-phase-short') { state.pomoRunning = false; state.pomoPhase = 'short'; state.pomoSecs = 5 * 60; renderPage(); }
        else if (a === 'pomo-phase-focus') { state.pomoRunning = false; state.pomoPhase = 'focus'; state.pomoSecs = 25 * 60; renderPage(); }
        else if (a === 'water-add') {
          state.waterMl = Math.min(3500, state.waterMl + 250);
          state.waterHours[new Date().getHours()] += 250;
          renderPage();
        }
        else if (a === 'water-sub') {
          state.waterMl = Math.max(0, state.waterMl - 250);
          const h = new Date().getHours();
          state.waterHours[h] = Math.max(0, state.waterHours[h] - 250);
          renderPage();
        }
        else if (a === 'water-rem') { state.waterReminders = !state.waterReminders; renderPage(); }
        else if (a === 'shelf-lan') { state.shelfLanOpen = !state.shelfLanOpen; state.shelfCopied = false; renderPage(); }
        else if (a === 'shelf-clear') {
          if (state.shelfClearArmed) { state.shelfClearArmed = false; state.shelfItems = []; }
          else { state.shelfClearArmed = true; setTimeout(() => { state.shelfClearArmed = false; if (state.page === 'shelf') renderPage(); }, 3000); }
          renderPage();
        }
        else if (a === 'shelf-copy-url') { state.shelfCopied = true; renderPage(); setTimeout(() => { state.shelfCopied = false; if (state.page === 'shelf') renderPage(); }, 1500); }
        else if (a === 'todo-toggle') {
          const id = Number(el.dataset.todoId);
          const item = state.todos.find((x) => x.id === id);
          if (item) { item.done = !item.done; renderPage(); }
        }
        else if (a === 'clip-tab') { state.clipTab = el.dataset.tab; renderPage(); }
        else if (a === 'clip-copy') { state.clipCopiedFlash = true; renderPage(); setTimeout(() => { state.clipCopiedFlash = false; if (state.page === 'clipboard') renderPage(); }, 1400); }
        else if (a === 'note-add' && state.noteDraft.trim()) {
          state.notes.unshift({ id: Date.now(), text: state.noteDraft.trim() });
          state.noteDraft = ''; renderPage();
        }
        else if (a === 'dash-prev' || a === 'dash-next') {
          const slot = Number(el.dataset.slot);
          const d = a === 'dash-next' ? 1 : -1;
          if (slot === 0) state.dashLeft = (state.dashLeft + d + 6) % 6;
          else state.dashRight = (state.dashRight + d + 6) % 6;
          renderPage();
        }
        else if (a === 'rec-pause') { state.recPaused = !state.recPaused; updateClosedChrome(); renderPage(); }
        else if (a === 'rec-stop' || a === 'rec-cancel') {
          state.recording = false; state.recPaused = false; state.page = 'music';
          updateNotchChrome(); renderPage();
        }
      });
    }
  }

  function tickLrc(nowMs) {
    if (state.lastRafMs === 0) state.lastRafMs = nowMs;
    const dt = Math.min(0.05, Math.max(0, (nowMs - state.lastRafMs) / 1000));
    state.lastRafMs = nowMs;

    if (state.playing) {
      state.songTime = (state.songTime + dt) % LRC_DURATION;
    }

    // Update Bento Card 1 smooth karaoke sweep
    const pvSweep = $('#pvLyricSweep');
    if (pvSweep) {
      const p = ((state.songTime % 4.0) / 3.4);
      const pct = Math.max(0, Math.min(100, p * 100));
      pvSweep.style.setProperty('--pv-wf', `${pct.toFixed(1)}%`);
    }

    // Update Music progress bar & timestamps smoothly
    if (state.notchState === 'expanded' && state.page === 'music') {
      const fill = $('#musicProgFill');
      const elp = $('#musicElapsed');
      const rem = $('#musicRemain');
      if (fill) fill.style.width = `${((state.songTime / LRC_DURATION) * 100).toFixed(2)}%`;
      if (elp) elp.textContent = fmtTime(Math.floor(state.songTime));
      if (rem) rem.textContent = `-${fmtTime(Math.ceil(Math.max(0, LRC_DURATION - state.songTime)))}`;
      if (state.lyricsMode) updateLyricsFrame();
    }

    // Update Closed Notch live lyrics (crossfade only when line changes)
    if (state.notchState === 'closed' && state.playing && !state.recording) {
      updateClosedChrome();
    }

    requestAnimationFrame(tickLrc);
  }

  function startTimers() {
    setInterval(updateClock, 15000);
    requestAnimationFrame(tickLrc);

    setInterval(() => {
      state.cpu = Math.min(48, Math.max(8, state.cpu + Math.round((Math.random() - 0.5) * 8)));
      state.gpu = Math.min(42, Math.max(10, state.gpu + Math.round((Math.random() - 0.5) * 6)));
      state.ram = Math.min(62, Math.max(36, state.ram + Math.round((Math.random() - 0.5) * 2)));
      if (state.notchState === 'expanded' && state.page === 'dashboard') renderPage();
    }, 2600);

    setInterval(() => {
      if (state.pomoRunning) {
        const total = state.pomoPhase === 'short' ? 5 * 60 : 25 * 60;
        state.pomoSecs = state.pomoSecs > 0 ? state.pomoSecs - 1 : total;
        if (state.notchState === 'expanded' && state.page === 'pomodoro') {
          const el = $('#notchPageBody .pg-pomo-time');
          if (el) el.textContent = fmtTime(state.pomoSecs);
          const circle = $('#pomoRingWrap svg.ring-svg circle:nth-child(2)');
          if (circle) {
            const r = (72 - 6) / 2;
            const c = 2 * Math.PI * r;
            const pct = Math.max(4, ((total - state.pomoSecs) / total) * 100);
            circle.setAttribute('stroke-dasharray', `${((pct / 100) * c).toFixed(1)} ${c.toFixed(1)}`);
          }
        }
      }
      if (state.recording && !state.recPaused) {
        state.recSecs += 1;
        updateClosedChrome();
        if (state.notchState === 'expanded' && state.page === 'recorder') {
          const el = $('#notchPageBody .pg-rec-time');
          if (el) el.textContent = fmtTime(state.recSecs);
        }
      }
    }, 1000);
  }

  function syncLatestRelease() {
    if (typeof fetch !== 'function') return;
    fetch(REPO_API_LATEST, { headers: { Accept: 'application/vnd.github+json' } })
      .then((res) => (res.ok ? res.json() : null))
      .then((data) => {
        if (!data || !Array.isArray(data.assets)) return;
        const ver = (data.tag_name || '').replace(/^v/, '') || FALLBACK_VERSION;
        const x64 = data.assets.find((a) => /x64\.zip$/i.test(a.name));
        const arm64 = data.assets.find((a) => /arm64\.zip$/i.test(a.name));
        if ($('#heroVersionBadge')) $('#heroVersionBadge').textContent = `v${ver}`;
        const x64Url = x64 ? x64.browser_download_url : (data.html_url || REPO_RELEASES_LATEST);
        const armUrl = arm64 ? arm64.browser_download_url : (data.html_url || REPO_RELEASES_LATEST);
        ['#heroBtnX64', '#dlBtnX64'].forEach((s) => { if ($(s)) $(s).href = x64Url; });
        ['#heroBtnArm64', '#dlBtnArm64'].forEach((s) => { if ($(s)) $(s).href = armUrl; });
      })
      .catch(() => { /* Keep fallback v2.2.2 */ });
  }

  // Boot
  hydrateStaticIcons();
  hydrateBentoVisuals();
  updateStatusBar();
  updateClock();
  bindEvents();
  applyI18n();
  startTimers();
  syncLatestRelease();
})();
