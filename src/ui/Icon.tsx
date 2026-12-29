import { Image, token } from "nsh";

type IconSpec = string | {
  readonly dim?: string;
  readonly dimFill?: string;
  readonly fill?: string;
  readonly stroke?: string;
  readonly dimWidth?: number;
  readonly dimOpacity?: number;
  readonly dimFillOpacity?: number;
  readonly strokeWidth?: number;
};

// Shared 24-point geometry fragments for cohesive body-part and Wi-Fi icon families.
const TORSO_SILHOUETTE =
  "M12 1.8a1.75 1.75 0 1 0 0 3.5 1.75 1.75 0 1 0 0-3.5Z"
  + "M9.4 6.8h5.2l2.8 1a1.9 1.9 0 0 1 1.2 2.2l-.7 3.2a6 6 0 0 0 0 2.6l.6 3a1.6 1.6 0 0 1-1.6 2H7.1a1.6 1.6 0 0 1-1.6-2l.6-3a6 6 0 0 0 0-2.6l-.7-3.2a1.9 1.9 0 0 1 1.2-2.2Z";
const PELVIS_BAR =
  "M6.8 2.8h10.4a1.5 1.5 0 0 1 1.5 1.5v.2a1.5 1.5 0 0 1-1.5 1.5H6.8a1.5 1.5 0 0 1-1.5-1.5v-.2a1.5 1.5 0 0 1 1.5-1.5Z";
const THIGH_L =
  "M6.3 6.9h4.3c.6 0 1 .5 1 1.1l-.4 4.2c0 .6-.5 1-1.1 1H7.2c-.6 0-1-.4-1.1-1l-.5-4.2c0-.6.4-1.1.7-1.1Z";
const THIGH_R =
  "M13.4 6.9h4.3c.3 0 .7.5.7 1.1l-.5 4.2c-.1.6-.5 1-1.1 1h-2.9c-.6 0-1.1-.4-1.1-1l-.4-4.2c0-.6.4-1.1 1-1.1Z";
const SHIN_L =
  "M7 14.1h3.2c.6 0 1 .5.9 1.1l-.4 3.1c-.1.6-.5 1-1.1 1H7.5c-.6 0-1-.4-1-1l-.4-3.1c-.1-.6.3-1.1.9-1.1Z";
const SHIN_R =
  "M13.8 14.1H17c.6 0 1 .5.9 1.1l-.4 3.1c0 .6-.4 1-1 1h-2.1c-.6 0-1-.4-1.1-1l-.4-3.1c-.1-.6.3-1.1.9-1.1Z";
const ANKLE_L = "M5.4 20.9a.9.9 0 0 1 .9-.9h3.8a.9.9 0 0 1 0 1.8H6.3a.9.9 0 0 1-.9-.9Z";
const ANKLE_R = "M13.9 20.9a.9.9 0 0 1 .9-.9h3.8a.9.9 0 0 1 0 1.8h-3.8a.9.9 0 0 1-.9-.9Z";
const FOOT_L =
  "M8.3 3.2c1.4 0 2.3 1.2 2.3 3.2 0 2.4-.5 4.7-1.1 6.1-.3.7-.9 1.1-1.7 1.1-1.1 0-2-.7-2.4-1.8-.6-1.5-1-3.4-1-5.1 0-2.1 1.6-3.5 3.9-3.5Z"
  + "M7.8 15.1c1.3 0 2.2 1 2.2 2.5 0 1.7-.9 3.1-2.3 3.1s-2.3-1.3-2.3-3c0-1.6 1-2.6 2.4-2.6Z";
const FOOT_R =
  "M15.7 3.2c-1.4 0-2.3 1.2-2.3 3.2 0 2.4.5 4.7 1.1 6.1.3.7.9 1.1 1.7 1.1 1.1 0 2-.7 2.4-1.8.6-1.5 1-3.4 1-5.1 0-2.1-1.6-3.5-3.9-3.5Z"
  + "M16.2 15.1c-1.3 0-2.2 1-2.2 2.5 0 1.7.9 3.1 2.3 3.1s2.3-1.3 2.3-3c0-1.6-1-2.6-2.4-2.6Z";
const ARMS_SILHOUETTE =
  "M12 3.5a2.1 2.1 0 1 0 0 4.2 2.1 2.1 0 1 0 0-4.2Z"
  + "M8.6 10.2c1.1-.5 2.2-.7 3.4-.7s2.3.2 3.4.7l-.7 8.8H9.3Z"
  + "M8.2 10.4 5 14.3 3.2 19.6M15.8 10.4 19 14.3 20.8 19.6";
const WIFI_ARC_1 = "M9.05 15.37a3.7 3.7 0 0 1 5.91 0";
const WIFI_ARC_2 = "M6.09 13.15a7.4 7.4 0 0 1 11.82 0";
const WIFI_ARC_3 = "M3.14 10.92a11.1 11.1 0 0 1 17.73 0";
const WIFI_DOT = "M12 16.45a1.25 1.25 0 1 1 0 2.5 1.25 1.25 0 0 1 0-2.5Z";

// A 24-point line grid with round caps and 2-point strokes throughout.
const paths = {
  "activity": "M3 12h4l3-7 4 14 3-7h4",
  "alert-circle": "M12 8v4m0 4h.01M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0Z",
  "alert-triangle": "M10.3 4.1 2.5 17.6A2 2 0 0 0 4.2 21h15.6a2 2 0 0 0 1.7-3.4L13.7 4.1a2 2 0 0 0-3.4 0ZM12 9v4m0 4h.01",
  "arrow-down": "M12 5v14m-7-7 7 7 7-7",
  "arrow-left": "M19 12H5m7-7-7 7 7 7",
  "arrow-right": "M5 12h14m-7-7 7 7-7 7",
  "arrow-up": "M12 19V5m-7 7 7-7 7 7",
  "bar-chart": "M3 3v18h18M8 17v-5m5 5V9m5 8V6",
  "battery": "M5 7h13a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2Zm18 3v4M7 10v4m4-4v4m4-4v4",
  "battery-0": "M5 7h13a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2Zm18 3v4",
  "battery-1": "M5 7h13a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2Zm18 3v4M7 10v4",
  "battery-2": "M5 7h13a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2Zm18 3v4M7 10v4m4-4v4",
  "battery-charging": "M8 7H5a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2h1.5M16.5 7H18a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H15M23 10v4M12.5 7 9.5 12h4l-3 5",
  "bell": "M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9m4.3 13a1.94 1.94 0 0 0 3.4 0",
  "body": "M12 3.8a2.1 2.1 0 1 0 0 4.2 2.1 2.1 0 1 0 0-4.2ZM6.2 10.8h11.6M12 10.8v4.6m0 0-3 5.4M12 15.4l3 5.4",
  "body-fingers-left": {
    dim: "M6.5 12v3a4 4 0 0 0 4 4h2a4 4 0 0 0 3.2-1.6l2.5-3.2a1.2 1.2 0 0 0-1.9-1.5L15 14",
    dimWidth: 1.6,
    stroke: "M7.5 11.5V7.5M10.2 11V5.5M12.8 11V6M15.3 11.5V8",
  },
  "body-fingers-right": {
    dim: "M17.5 12v3a4 4 0 0 1-4 4h-2a4 4 0 0 1-3.2-1.6l-2.5-3.2a1.2 1.2 0 0 1 1.9-1.5L9 14",
    dimWidth: 1.6,
    stroke: "M16.5 11.5V7.5M13.8 11V5.5M11.2 11V6M8.7 11.5V8",
  },
  "body-foot-left": { dimFill: FOOT_R, dimFillOpacity: 0.32, fill: FOOT_L },
  "body-foot-right": { dimFill: FOOT_L, dimFillOpacity: 0.32, fill: FOOT_R },
  "body-hand-left": {
    dim: "M6.8 12.2V8.2a1.1 1.1 0 0 1 2.2 0V11m0-4.5a1.1 1.1 0 0 1 2.2 0V11m0-4.8a1.1 1.1 0 0 1 2.2 0V11m0-3.2a1.1 1.1 0 0 1 2.2 0v5l1.4-1.3a1.1 1.1 0 0 1 1.6 1.5l-3.1 3.8a3.6 3.6 0 0 1-2.8 1.3H9.8a3 3 0 0 1-3-3Z",
    dimWidth: 1.6,
    fill: "M7.5 17.8h6.4a1.3 1.3 0 0 1 1.3 1.3v.8a1.3 1.3 0 0 1-1.3 1.3H7.5a1.3 1.3 0 0 1-1.3-1.3v-.8a1.3 1.3 0 0 1 1.3-1.3Z",
  },
  "body-hand-right": {
    dim: "M17.2 12.2V8.2a1.1 1.1 0 0 0-2.2 0V11m0-4.5a1.1 1.1 0 0 0-2.2 0V11m0-4.8a1.1 1.1 0 0 0-2.2 0V11m0-3.2a1.1 1.1 0 0 0-2.2 0v5l-1.4-1.3a1.1 1.1 0 0 0-1.6 1.5l3.1 3.8a3.6 3.6 0 0 0 2.8 1.3h.9a3 3 0 0 0 3-3Z",
    dimWidth: 1.6,
    fill: "M10.1 17.8h6.4a1.3 1.3 0 0 1 1.3 1.3v.8a1.3 1.3 0 0 1-1.3 1.3h-6.4a1.3 1.3 0 0 1-1.3-1.3v-.8a1.3 1.3 0 0 1 1.3-1.3Z",
  },
  "body-hip": {
    dim: TORSO_SILHOUETTE,
    dimWidth: 1.6,
    fill: "M6.9 17.3h10.2a1.1 1.1 0 0 1 1.1 1.4l-.3 1.2a1.3 1.3 0 0 1-1.3 1H7.4a1.3 1.3 0 0 1-1.3-1l-.3-1.2a1.1 1.1 0 0 1 1.1-1.4Z",
  },
  "body-lower-arm-left": { dim: ARMS_SILHOUETTE, dimWidth: 1.6, stroke: "M4.9 14.9 3.2 19.5", strokeWidth: 3.1 },
  "body-lower-arm-right": { dim: ARMS_SILHOUETTE, dimWidth: 1.6, stroke: "M19.1 14.9 20.8 19.5", strokeWidth: 3.1 },
  "body-lower-chest": {
    dim: TORSO_SILHOUETTE,
    dimWidth: 1.6,
    fill: "M7.6 11h8.8a1.1 1.1 0 0 1 1.1 1.3l-.2 1.3a1.1 1.1 0 0 1-1.1.9H7.8a1.1 1.1 0 0 1-1.1-.9l-.2-1.3A1.1 1.1 0 0 1 7.6 11Z",
  },
  "body-lower-leg-left": { dimFill: PELVIS_BAR + THIGH_L + THIGH_R + SHIN_R + ANKLE_L + ANKLE_R, fill: SHIN_L },
  "body-lower-leg-right": { dimFill: PELVIS_BAR + THIGH_L + THIGH_R + SHIN_L + ANKLE_L + ANKLE_R, fill: SHIN_R },
  "body-lower-waist": {
    dim: TORSO_SILHOUETTE,
    dimWidth: 1.6,
    fill: "M7.6 15.5h8.8a1 1 0 0 1 1 1v.8a1 1 0 0 1-1 1H7.6a1 1 0 0 1-1-1v-.8a1 1 0 0 1 1-1Z",
  },
  "body-neck": {
    dim: "M12 2.8a3.2 3.2 0 1 0 0 6.4 3.2 3.2 0 1 0 0-6.4ZM4.5 20.5c.8-3.6 3.5-5.5 7.5-5.5s6.7 1.9 7.5 5.5",
    dimWidth: 1.7,
    fill: "M9 10.6h6a1.4 1.4 0 0 1 1.4 1.4v1.1a1.4 1.4 0 0 1-1.4 1.4H9a1.4 1.4 0 0 1-1.4-1.4V12A1.4 1.4 0 0 1 9 10.6Z",
  },
  "body-shoulder-left": { dim: ARMS_SILHOUETTE, dimWidth: 1.6, stroke: "M9.4 9.7 6.8 10.6", strokeWidth: 3.3 },
  "body-shoulder-right": { dim: ARMS_SILHOUETTE, dimWidth: 1.6, stroke: "M14.6 9.7 17.2 10.6", strokeWidth: 3.3 },
  "body-toe-left": {
    dimFill: FOOT_L + FOOT_R,
    dimFillOpacity: 0.32,
    fill: "M8.3 3.2c1.4 0 2.3 1.2 2.3 3.2 0 .6-.1 1.2-.2 1.7H4.6c-.1-.5-.2-1-.2-1.4 0-2.1 1.6-3.5 3.9-3.5Z",
  },
  "body-toe-right": {
    dimFill: FOOT_L + FOOT_R,
    dimFillOpacity: 0.32,
    fill: "M15.7 3.2c-1.4 0-2.3 1.2-2.3 3.2 0 .6.1 1.2.2 1.7h5.8c.1-.5.2-1 .2-1.4 0-2.1-1.6-3.5-3.9-3.5Z",
  },
  "body-upper-arm-left": { dim: ARMS_SILHOUETTE, dimWidth: 1.6, stroke: "M7.2 11.6 4.8 14.6", strokeWidth: 3.1 },
  "body-upper-arm-right": { dim: ARMS_SILHOUETTE, dimWidth: 1.6, stroke: "M16.8 11.6 19.2 14.6", strokeWidth: 3.1 },
  "body-upper-chest": {
    dim: TORSO_SILHOUETTE,
    dimWidth: 1.6,
    fill: "M7.1 8.1h9.8a1.2 1.2 0 0 1 1.1 1.5l-.3 1.4a1.1 1.1 0 0 1-1.1.9H7.4a1.1 1.1 0 0 1-1.1-.9L6 9.6a1.2 1.2 0 0 1 1.1-1.5Z",
  },
  "body-upper-leg-left": { dimFill: PELVIS_BAR + THIGH_R + SHIN_L + SHIN_R + ANKLE_L + ANKLE_R, fill: THIGH_L },
  "body-upper-leg-right": { dimFill: PELVIS_BAR + THIGH_L + SHIN_L + SHIN_R + ANKLE_L + ANKLE_R, fill: THIGH_R },
  "body-upper-waist": {
    dim: TORSO_SILHOUETTE,
    dimWidth: 1.6,
    fill: "M8 13.5h8a1 1 0 0 1 1 1v.8a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1v-.8a1 1 0 0 1 1-1Z",
  },
  "bone": "M8.5 10.5 13.5 5.5a3 3 0 1 1 5-3 3 3 0 1 1 3 5l-5 5a3 3 0 1 1-5 3 3 3 0 1 1-3-5Z",
  "bug": "M8 9h8v6a4 4 0 0 1-8 0V9Zm1-3a3 3 0 0 1 6 0v3H9V6ZM4 13h4m8 0h4M5 8l3 2m11-2-3 2M5 18l3-2m11 2-3-2",
  "camera": "M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3ZM12 17a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z",
  "check": "m5 12 4 4L19 6",
  "checklist": "m3 6 2 2 3-3m-5 9 2 2 3-3m4-6h9m-9 8h9m-9 5h9",
  "chevron-down": "m6 9 6 6 6-6",
  "chevron-left": "m15 6-6 6 6 6",
  "chevron-right": "m9 6 6 6-6 6",
  "chevron-up": "m6 15 6-6 6 6",
  "circle": "M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0Z",
  "circle-help": "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0ZM9 9a3 3 0 0 1 6 0c0 2-3 2.5-3 4m0 4h.01",
  "clock": "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0Zm-10-5v5l3 2",
  "close": "m6 6 12 12M18 6 6 18",
  "controller": "M6 11h4M8 9v4M15 12h.01M18 10h.01M17.32 5H6.68a4 4 0 0 0-3.978 3.59c-.006.052-.01.101-.017.152C2.604 9.416 2 14.456 2 16a3 3 0 0 0 3 3c1 0 1.5-.5 2-1l1.414-1.414A2 2 0 0 1 9.828 16h4.344a2 2 0 0 1 1.414.586L17 18c.5.5 1 1 2 1a3 3 0 0 0 3-3c0-1.545-.604-6.584-.685-7.258-.007-.05-.011-.1-.017-.151A4 4 0 0 0 17.32 5Z",
  "copy": "M9 9h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2V11a2 2 0 0 1 2-2ZM5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1",
  "crosshair": "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0ZM22 12h-4M6 12H2M12 6V2M12 22v-4",
  "cube": "M12 2 3 7v10l9 5 9-5V7l-9-5Zm0 20V12m0 0 9-5m-9 5L3 7",
  "download": "M12 3v12m-5-5 5 5 5-5M5 15v4a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-4",
  "external-link": "M13 5h6v6m0-6-8 8m6 1v5H5V7h5",
  "eye": "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Zm10 3a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z",
  "eye-off": "M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49M14.084 14.158a3 3 0 0 1-4.242-4.242M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143M2 2l20 20",
  "folder": "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z",
  "footprints": "M7 16c-1.5 0-2.5-1.2-2.5-3 0-2.5 1.2-6 3-6s2.5 2.5 2 5.5c-.3 2-1.2 3.5-2.5 3.5Zm0 2.5a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3ZM17 12c-1.3 0-2.2-1.5-2.5-3.5-.5-3 .2-5.5 2-5.5s3 3.5 3 6c0 1.8-1 3-2.5 3Zm0 2.5a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3Z",
  "hand": "M18 11V6a1.5 1.5 0 0 0-3 0v4m0-5a1.5 1.5 0 0 0-3 0v5m0-4a1.5 1.5 0 0 0-3 0v7l-1.8-1.8a1.5 1.5 0 0 0-2.1 2.1l4.4 4.4A5 5 0 0 0 13 20h1a5 5 0 0 0 5-5v-4a1.5 1.5 0 0 0-3 0",
  "headset": "M5 7h14a3 3 0 0 1 3 3v4a3 3 0 0 1-3 3h-3.6a2 2 0 0 1-1.6-.8l-.8-1.1a1.25 1.25 0 0 0-2 0l-.8 1.1a2 2 0 0 1-1.6.8H5a3 3 0 0 1-3-3v-4a3 3 0 0 1 3-3Zm3.5 5a1 1 0 1 1-2 0 1 1 0 0 1 2 0Zm9 0a1 1 0 1 1-2 0 1 1 0 0 1 2 0Z",
  "home": "m3 10 9-7 9 7v10h-6v-6H9v6H3Z",
  "info": "M12 11v5m0-8h.01M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0Z",
  "keyboard": "M3 6h18a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2Zm3 4h.01M10 10h.01M14 10h.01M18 10h.01M6 14h.01M18 14h.01M9 14h6",
  "layout-grid": "M3 3h7v7H3Zm11 0h7v7h-7ZM3 14h7v7H3Zm11 0h7v7h-7Z",
  "loader": "M21 12a9 9 0 1 1-9-9",
  "lock": "M5 11h14v10H5Zm3 0V7a4 4 0 0 1 8 0v4m-4 4v2",
  "maximize": "M5 5h14v14H5Z",
  "menu": "M4 6h16M4 12h16M4 18h16",
  "minus": "M5 12h14",
  "moon": "M20.9 13.3A9 9 0 0 1 10.7 3.1a9 9 0 1 0 10.2 10.2Z",
  "more": "M13 12a1 1 0 1 1-2 0 1 1 0 0 1 2 0ZM20 12a1 1 0 1 1-2 0 1 1 0 0 1 2 0ZM6 12a1 1 0 1 1-2 0 1 1 0 0 1 2 0Z",
  "panel-right-close": "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm10 0v18m-7-12 3 3-3 3",
  "panel-right-open": "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm10 0v18m-4-12-3 3 3 3",
  "pause": "M9 5H6v14h3Zm9 0h-3v14h3Z",
  "pencil": "M17 3a2.8 2.8 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z",
  "play": "m8 5 12 7-12 7Z",
  "plug": "M12 22v-5M9 8V2M15 8V2M18 8v5a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V8Z",
  "plus": "M12 5v14M5 12h14",
  "power": "M18.36 6.64a9 9 0 1 1-12.73 0M12 2v10",
  "radio": "M12 12h.01M8.5 8.5a5 5 0 0 0 0 7m7-7a5 5 0 0 1 0 7M5.6 5.6a9 9 0 0 0 0 12.8m12.8-12.8a9 9 0 0 1 0 12.8",
  "record": "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-5 0a4 4 0 1 1-8 0 4 4 0 0 1 8 0Z",
  "refresh-cw": "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8m0-5v5h-5m5 4a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16m0 5v-5h5",
  "reset": "M3 12a9 9 0 1 1 3 6.7M3 5v7h7",
  "rotate-ccw": "M3 12a9 9 0 1 0 3-6.7L3 8m0-5v5h5",
  "router": "M4 14h16a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2Zm2.01 4H6m4.01 0H10m5-8v4m2.84-6.83a4 4 0 0 0-5.66 0m8.48-2.83a8 8 0 0 0-11.31 0",
  "ruler": "M3 16 16 3l5 5L8 21Zm4-4 3 3m1-7 3 3m1-7 3 3",
  "search": "M17 11A6 6 0 1 1 5 11a6 6 0 0 1 12 0Zm-1.7 4.3L21 21",
  "settings": "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2ZM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z",
  "globe": "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM2 12h20M12 2C6.5 7 6.5 17 12 22c5.5-5 5.5-15 0-20Z",
  "sliders": "M4 7h6m4 0h6M4 17h10m4 0h2M10 4v6m4 4v6m0-16v6m4 4v6",
  "table": "M3 4h18v16H3Zm0 5h18M3 14h18M10 4v16",
  "terminal": "m4 17 6-6-6-6m8 14h8",
  "tracker": "M9 5h6a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H9a3 3 0 0 1-3-3V8a3 3 0 0 1 3-3ZM6 9H3a1 1 0 0 0-1 1v4a1 1 0 0 0 1 1h3M18 9h3a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-3M12 10h.01M10 15h4",
  "trash": "M3 6h18m-2 0v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2m-6 5v6m4-6v6",
  "unlock": "M5 11h14v10H5Zm3 0V7a4 4 0 0 1 7.5-2M12 15v2",
  "upload": "M12 15V3m-5 5 5-5 5 5M5 15v4a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-4",
  "usb": "M11 7a1 1 0 1 1-2 0 1 1 0 0 1 2 0ZM5 20a1 1 0 1 1-2 0 1 1 0 0 1 2 0ZM4.7 19.3 19 5m2-2-3 1 2 2 1-3ZM9.26 7.68 5 12l2 5m3-3 5 2 3.5-3.5M18 12l1-1 1 1-1 1Z",
  "user": "M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2M16 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0Z",
  "wifi": { stroke: WIFI_ARC_3 + WIFI_ARC_2 + WIFI_ARC_1, strokeWidth: 1.9, fill: WIFI_DOT },
  "wifi-0": { dim: WIFI_ARC_3 + WIFI_ARC_2 + WIFI_ARC_1, dimWidth: 1.9, dimOpacity: 0.26, fill: WIFI_DOT },
  "wifi-1": { dim: WIFI_ARC_3 + WIFI_ARC_2, dimWidth: 1.9, dimOpacity: 0.26, stroke: WIFI_ARC_1, strokeWidth: 1.9, fill: WIFI_DOT },
  "wifi-2": { dim: WIFI_ARC_3, dimWidth: 1.9, dimOpacity: 0.26, stroke: WIFI_ARC_2 + WIFI_ARC_1, strokeWidth: 1.9, fill: WIFI_DOT },
  "wifi-off": {
    stroke: "M3.14 10.92A11.1 11.1 0 0 1 5.48 8.62M10.84 6.56A11.1 11.1 0 0 1 20.86 10.92M6.09 13.15A7.4 7.4 0 0 1 10.21 10.42M15.01 10.84A7.4 7.4 0 0 1 17.91 13.15M9.05 15.37A3.7 3.7 0 0 1 13.14 14.08M3 5l18 15",
    strokeWidth: 1.9,
    fill: WIFI_DOT,
  },
  "wrench": "M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.106-3.105c.32-.322.863-.22.983.218a6 6 0 0 1-8.259 7.057l-7.91 7.91a1 1 0 0 1-2.999-3l7.91-7.91a6 6 0 0 1 7.057-8.259c.438.12.54.662.219.984Z",
  "zap": "M13 2 3 14h9l-1 8 10-12h-9l1-8Z",
} as const satisfies Record<string, IconSpec>;

export type IconName = keyof typeof paths;
export type IconTone = "foreground" | "muted-foreground" | "primary" | "primary-foreground" |
  "secondary-foreground" | "accent-foreground" | "ring" | "success" | "warning" | "warning-text" | "destructive" | "special" | "lock";

function svgSource(spec: IconSpec) {
  if (typeof spec === "string") {
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="${spec}"/></svg>`;
    return `data:image/svg+xml,${encodeURIComponent(svg)}`;
  }
  const layers: string[] = [];
  if (spec.dimFill) {
    layers.push(`<path d="${spec.dimFill}" fill="currentColor" fill-opacity="${spec.dimFillOpacity ?? 0.34}" stroke="none"/>`);
  }
  if (spec.dim) {
    layers.push(`<path d="${spec.dim}" stroke="currentColor" stroke-opacity="${spec.dimOpacity ?? 0.38}" stroke-width="${spec.dimWidth ?? 1.7}"/>`);
  }
  if (spec.fill) {
    layers.push(`<path d="${spec.fill}" fill="currentColor" stroke="none"/>`);
  }
  if (spec.stroke) {
    layers.push(`<path d="${spec.stroke}" stroke="currentColor" stroke-width="${spec.strokeWidth ?? 2}"/>`);
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke-linecap="round" stroke-linejoin="round">${layers.join("")}</svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

const sources = new Map(Object.entries(paths).map(([name, spec]) => [name, svgSource(spec)]));

/** Runtime guard for icon names originating outside typed app code (such as plugins). */
export function isIconName(name: string): name is IconName {
  return sources.has(name);
}

export function batteryLevelIcon(pct: number | null | undefined, charging: boolean): IconName {
  if (charging) return "battery-charging";
  if (pct == null || !Number.isFinite(pct)) return "battery-0";
  const clamped = Math.min(1, Math.max(0, pct));
  if (clamped < 0.15) return "battery-0";
  if (clamped < 0.45) return "battery-1";
  if (clamped < 0.8) return "battery-2";
  return "battery";
}

export function batteryLevelTone(pct: number | null | undefined, charging: boolean): IconTone {
  if (charging) return "success";
  if (pct == null || !Number.isFinite(pct)) return "muted-foreground";
  const clamped = Math.min(1, Math.max(0, pct));
  if (clamped > 0.4) return "success";
  if (clamped > 0.2) return "warning";
  return "destructive";
}

export function signalLevelPercent(rssiDbm: number | null | undefined): number | null {
  if (rssiDbm == null || !Number.isFinite(rssiDbm)) return null;
  return Math.min(1, Math.max(0, (rssiDbm + 95) / 55));
}

export function signalLevelIcon(rssiDbm: number | null | undefined, hasPing?: boolean): IconName {
  const pct = signalLevelPercent(rssiDbm);
  if (pct == null) return hasPing ? "wifi" : "wifi-0";
  if (pct < 0.2) return "wifi-0";
  if (pct < 0.5) return "wifi-1";
  if (pct < 0.75) return "wifi-2";
  return "wifi";
}

export function signalLevelTone(rssiDbm: number | null | undefined, hasPing?: boolean): IconTone {
  const pct = signalLevelPercent(rssiDbm);
  if (pct == null) return hasPing ? "success" : "muted-foreground";
  if (pct > 0.4) return "success";
  if (pct > 0.2) return "warning";
  return "destructive";
}

const RTL_FLIPPED_ICONS: ReadonlySet<IconName> = new Set([
  "arrow-left",
  "arrow-right",
  "chevron-left",
  "chevron-right",
  "panel-right-close",
  "panel-right-open",
]);

/** Renders a token-tinted SVG. Omit the label for a decorative glyph. */
export function Icon(props: { name: IconName; size?: number; tone?: IconTone; accessibilityLabel?: string; class?: string }) {
  return (
    <Image
      src={sources.get(props.name)!}
      class={`shrink-0 ${RTL_FLIPPED_ICONS.has(props.name) ? "rtl:-scale-x-100" : ""} ${props.class ?? ""}`}
      style={{ width: props.size ?? 16, height: props.size ?? 16, tintColor: token(props.tone ?? "foreground") }}
      accessible={props.accessibilityLabel !== undefined}
      accessibilityLabel={props.accessibilityLabel}
      role="image"
    />
  );
}
