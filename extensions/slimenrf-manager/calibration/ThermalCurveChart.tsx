import { writeFile } from "fs/promises";
import { computed, Image, signal, Text, token, View } from "nsh";
import { typeSmStyle, typeXsStyle, type PluginTranslate } from "../helpers";
import type { DangoFbtPluginUi } from "../host";

export type ThermalPair = readonly [number, number];

export interface ThermalAxisStatistics {
  readonly linearSlope: number | null;
  readonly linearResidualSumSquares: number | null;
  readonly mlsResidualSumSquares: number | null;
  readonly adjacentSlopeRange: ThermalPair | null;
  readonly biasRange: number;
}

export interface ThermalAxisSnapshot {
  readonly raw: readonly ThermalPair[];
  readonly linear: readonly ThermalPair[];
  readonly mls: readonly ThermalPair[];
  readonly mlsBand: readonly (readonly [number, number, number])[];
  readonly extrapolationLow: readonly ThermalPair[];
  readonly extrapolationHigh: readonly ThermalPair[];
  readonly statistics: ThermalAxisStatistics;
}

export interface ThermalDumpAnalysisSnapshot {
  readonly temperatureRangeC: ThermalPair | null;
  readonly slotIndices: readonly number[];
  readonly axes: readonly [ThermalAxisSnapshot, ThermalAxisSnapshot, ThermalAxisSnapshot];
}

export interface ThermalDumpPoint {
  readonly slotIndex: number;
  readonly temperatureC: number;
  readonly biasDps: readonly [number, number, number];
}

export interface ThermalDump {
  readonly points: readonly ThermalDumpPoint[];
}

export interface ThermalCurveChartProps {
  analysis: ThermalDumpAnalysisSnapshot;
  ui: DangoFbtPluginUi;
  t: PluginTranslate;
  disabled?: boolean;
  onExportSvg?: () => Promise<void>;
}

const AXES = ["X", "Y", "Z"] as const;
const CHART_HEIGHT = 152;
const BAND_DPS = 0.01;
const INTERIOR_SAMPLES = 100;
const EXTRAPOLATION_SAMPLES = 50;
const EXTRAPOLATION_C = 6.0;
const BOUNDARY_C = 4.0;
const MLS_SCALE_C = 2.5;
const MLS_MIN_WEIGHT = 0.03;
const MLS_POINTS = 10;
const MLS_SINGULAR = 1e-10;

const MAX_POINTS = 512;
const MAX_LINE_BYTES = 4_096;
const MAX_DUMP_BYTES = 256 * 1_024;
const F32_MAX = 3.4028234663852886e38;
const DECIMAL_FLOAT_RE = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;

const LEGACY_HEADER_PREFIX = "Dumping ";
const LEGACY_HEADER_SUFFIX = " collected temperature calibration points:";
const LEGACY_END_MARKER = "End of dump";
const LEGACY_END_PREFIX = "End of dump. Total points printed: ";
const LEGACY_EMPTY = "No temperature calibration points have been collected.";

const COMPACT_HEADER_MARKER = "T-Cal dump";
const COMPACT_HEADER_PREFIX = "T-Cal dump (";
const COMPACT_HEADER_SUFFIX = " pts):";
const COMPACT_END_MARKER = "Total:";
const COMPACT_END_PREFIX = "Total: ";
const COMPACT_EMPTY = "No T-Cal points";
const UNAVAILABLE = "Command unavailable in this firmware";

type DumpFormat = "legacy" | "compact";
type DumpHeader = { readonly format: DumpFormat; readonly declared: number };

function parseUnsignedInt(text: string): number | null {
  if (!text || !/^\d+$/.test(text)) return null;
  const parsed = Number.parseInt(text, 10);
  return Number.isSafeInteger(parsed) ? parsed : null;
}

function parseHeader(line: string): DumpHeader | null {
  if (line.startsWith(LEGACY_HEADER_PREFIX) && line.includes("temperature calibration")) {
    if (!line.endsWith(LEGACY_HEADER_SUFFIX)) {
      throw new Error("malformed temperature calibration dump header");
    }
    const countText = line.slice(LEGACY_HEADER_PREFIX.length, line.length - LEGACY_HEADER_SUFFIX.length);
    const declared = parseUnsignedInt(countText);
    if (declared === null) throw new Error("malformed temperature calibration dump header");
    return { format: "legacy", declared };
  }
  if (
    line === COMPACT_HEADER_MARKER
    || (line.startsWith(COMPACT_HEADER_MARKER) && /^[ (:]/.test(line.slice(COMPACT_HEADER_MARKER.length)))
  ) {
    if (!line.startsWith(COMPACT_HEADER_PREFIX) || !line.endsWith(COMPACT_HEADER_SUFFIX)) {
      throw new Error("malformed temperature calibration dump header");
    }
    const countText = line.slice(COMPACT_HEADER_PREFIX.length, line.length - COMPACT_HEADER_SUFFIX.length);
    const declared = parseUnsignedInt(countText);
    if (declared === null) throw new Error("malformed temperature calibration dump header");
    return { format: "compact", declared };
  }
  return null;
}

function columnHeaderFormat(line: string): DumpFormat | null {
  const fields = line.split("|").map((part) => part.trim());
  let format: DumpFormat | null = null;
  if (fields[0] === "Index" && fields[1] === "Temp (C)") format = "legacy";
  else if (fields[0] === "Idx" && fields[1] === "Temp(C)") format = "compact";
  else return null;
  if (
    fields[2] === "Bias X"
    && fields[3] === "Bias Y"
    && fields[4] === "Bias Z"
    && (fields.length === 5 || (fields.length === 6 && fields[5] === ""))
  ) {
    return format;
  }
  return null;
}

function looksNumeric(line: string): boolean {
  return /^[0-9+-]/.test(line);
}

function looksLikeDumpRow(line: string): boolean {
  const pipe = line.indexOf("|");
  if (pipe < 0) return false;
  const first = line.slice(0, pipe).trim();
  const digits = first.startsWith("+") || first.startsWith("-") ? first.slice(1) : first;
  return digits.length > 0 && /^\d+$/.test(digits);
}

function utf8CharBytes(text: string, index: number): readonly [number, number] {
  const code = text.charCodeAt(index);
  if (code <= 0x7f) return [1, 1];
  if (code <= 0x7ff) return [2, 1];
  if (code >= 0xd800 && code <= 0xdbff && index + 1 < text.length) {
    const next = text.charCodeAt(index + 1);
    if (next >= 0xdc00 && next <= 0xdfff) return [4, 2];
  }
  return [3, 1];
}

function utf8ByteLength(text: string): number {
  let bytes = 0;
  for (let i = 0; i < text.length; ) {
    const [charBytes, units] = utf8CharBytes(text, i);
    bytes += charBytes;
    i += units;
  }
  return bytes;
}

function stripAnsiLines(text: string): string[] {
  if (utf8ByteLength(text) > MAX_DUMP_BYTES) {
    throw new Error(`dump exceeds ${MAX_DUMP_BYTES} input bytes`);
  }
  const lines: string[] = [];
  let line = "";
  let lineBytes = 0;
  let escape: "text" | "start" | "csi" | "osc" | "oscTerminator" = "text";

  for (let i = 0; i < text.length; ) {
    const code = text.charCodeAt(i);
    if (code === 0x0a) {
      if (escape !== "text") throw new Error("dump contains an incomplete or invalid ANSI escape");
      lines.push(line);
      line = "";
      lineBytes = 0;
      i += 1;
      continue;
    }
    const [charBytes, units] = utf8CharBytes(text, i);
    lineBytes += charBytes;
    if (lineBytes > MAX_LINE_BYTES) {
      throw new Error(`dump line exceeds ${MAX_LINE_BYTES} input bytes`);
    }
    switch (escape) {
      case "text":
        if (code === 0x1b) escape = "start";
        else if (code !== 0x0d) line += units === 2 ? text.slice(i, i + 2) : text[i];
        break;
      case "start":
        if (code === 0x5b) escape = "csi";
        else if (code === 0x5d) escape = "osc";
        else if (code >= 0x40 && code <= 0x5f) escape = "text";
        else throw new Error("dump contains an incomplete or invalid ANSI escape");
        break;
      case "csi":
        if (code >= 0x40 && code <= 0x7e) escape = "text";
        else if (code < 0x20 || code > 0x3f) {
          throw new Error("dump contains an incomplete or invalid ANSI escape");
        }
        break;
      case "osc":
        if (code === 0x07) escape = "text";
        else if (code === 0x1b) escape = "oscTerminator";
        break;
      case "oscTerminator":
        if (code === 0x5c) escape = "text";
        else throw new Error("dump contains an incomplete or invalid ANSI escape");
        break;
    }
    i += units;
  }
  if (escape !== "text") throw new Error("dump contains an incomplete or invalid ANSI escape");
  if (line.length > 0) lines.push(line);
  return lines;
}

/** Parses firmware `tcal dump` console text (legacy and compact formats). */
export function parseThermalDumpText(text: string): ThermalDump {
  const lines = stripAnsiLines(text);
  let header: DumpHeader | null = null;
  const points: ThermalDumpPoint[] = [];
  const seen = new Set<number>();

  for (let idx = 0; idx < lines.length; idx++) {
    const lineNumber = idx + 1;
    let rawLine = lines[idx];
    if (lineNumber === 1 && rawLine.startsWith("\uFEFF")) {
      rawLine = rawLine.slice(1);
    }
    const line = rawLine.trim();
    if (line === UNAVAILABLE) {
      throw new Error("temperature calibration command is unavailable in this firmware");
    }
    if (line === LEGACY_EMPTY || line === COMPACT_EMPTY) {
      if (header !== null) throw new Error("a second dump header appeared before completion");
      return { points: [] };
    }
    const parsedHeader = parseHeader(line);
    if (parsedHeader !== null) {
      if (header !== null) throw new Error("a second dump header appeared before completion");
      if (parsedHeader.declared > MAX_POINTS) {
        throw new Error(`dump exceeds the host limit of ${MAX_POINTS} points`);
      }
      header = parsedHeader;
      continue;
    }
    if (line.startsWith(LEGACY_END_MARKER)) {
      if (!header) throw new Error("a dump row or terminator appeared before its header");
      if (header.format !== "legacy" || !line.startsWith(LEGACY_END_PREFIX)) {
        throw new Error("malformed temperature calibration dump terminator");
      }
      const printed = parseUnsignedInt(line.slice(LEGACY_END_PREFIX.length));
      if (printed === null) throw new Error("malformed temperature calibration dump terminator");
      if (printed !== header.declared || printed !== points.length) {
        throw new Error(`dump counts disagree: header ${header.declared}, final ${printed}, parsed ${points.length}`);
      }
      return { points };
    }
    if (line.startsWith(COMPACT_END_MARKER)) {
      const printed = line.startsWith(COMPACT_END_PREFIX)
        ? parseUnsignedInt(line.slice(COMPACT_END_PREFIX.length))
        : null;
      if (!header) {
        if (printed !== null) throw new Error("a dump row or terminator appeared before its header");
        continue;
      }
      if (header.format !== "compact" || printed === null) {
        throw new Error("malformed temperature calibration dump terminator");
      }
      if (printed !== header.declared || printed !== points.length) {
        throw new Error(`dump counts disagree: header ${header.declared}, final ${printed}, parsed ${points.length}`);
      }
      return { points };
    }
    if (!line || /^-+$/.test(line)) continue;
    const colFormat = columnHeaderFormat(line);
    if (colFormat !== null) {
      if (!header) throw new Error("a dump row or terminator appeared before its header");
      if (header.format !== colFormat) throw new Error(`malformed calibration point at line ${lineNumber}`);
      continue;
    }
    if (line.startsWith("[") && line.includes("] ")) continue;

    if (header !== null) {
      if (line.includes("|") || looksNumeric(line)) {
        const fields = line.split("|").map((part) => part.trim());
        if (fields.length < 5 || fields.length > 6 || (fields.length === 6 && fields[5] !== "")) {
          throw new Error(`malformed calibration point at line ${lineNumber}`);
        }
        const slotIndex = parseUnsignedInt(fields[0]);
        if (slotIndex === null) throw new Error(`malformed calibration point at line ${lineNumber}`);
        if (slotIndex >= MAX_POINTS) {
          throw new Error(`firmware slot ${slotIndex} exceeds host slot limit ${MAX_POINTS}`);
        }
        const values: number[] = [];
        for (let fieldIdx = 1; fieldIdx <= 4; fieldIdx++) {
          const textVal = fields[fieldIdx];
          if (!DECIMAL_FLOAT_RE.test(textVal)) {
            throw new Error(`malformed calibration point at line ${lineNumber}`);
          }
          const parsed = Number(textVal);
          if (!Number.isFinite(parsed)) {
            throw new Error(`non-finite calibration value at line ${lineNumber}`);
          }
          if (Math.abs(parsed) > F32_MAX) {
            throw new Error(`calibration value at line ${lineNumber} exceeds firmware float32 magnitude`);
          }
          values.push(parsed);
        }
        if (seen.has(slotIndex)) throw new Error(`duplicate firmware slot ${slotIndex}`);
        if (points.length === MAX_POINTS) {
          throw new Error(`dump exceeds the host limit of ${MAX_POINTS} points`);
        }
        seen.add(slotIndex);
        points.push({
          slotIndex,
          temperatureC: values[0],
          biasDps: [values[1], values[2], values[3]],
        });
      }
    } else if (looksLikeDumpRow(line)) {
      throw new Error("a dump row or terminator appeared before its header");
    }
  }

  throw new Error(
    header !== null
      ? "temperature calibration dump has no final terminator"
      : "no temperature calibration dump response found",
  );
}

interface LinearFit {
  readonly xScale: number;
  readonly yScale: number;
  readonly xMean: number;
  readonly yMean: number;
  readonly normalizedSlope: number;
}

function finiteOrNull(value: number): number | null {
  return Number.isFinite(value) ? value : null;
}

function evalLinear(fit: LinearFit, temperature: number): number {
  return (fit.normalizedSlope * (temperature / fit.xScale - fit.xMean) + fit.yMean) * fit.yScale;
}

function fitLinear(points: readonly ThermalDumpPoint[], axis: 0 | 1 | 2): LinearFit {
  const count = points.length;
  let xScale = 1.0;
  let yScale = 1.0;
  let minTemp = Infinity;
  let maxTemp = -Infinity;
  for (const point of points) {
    xScale = Math.max(xScale, Math.abs(point.temperatureC));
    yScale = Math.max(yScale, Math.abs(point.biasDps[axis]));
    minTemp = Math.min(minTemp, point.temperatureC);
    maxTemp = Math.max(maxTemp, point.temperatureC);
  }
  let xMean = 0;
  let yMean = 0;
  for (const point of points) {
    xMean += point.temperatureC / xScale / count;
    yMean += point.biasDps[axis] / yScale / count;
  }
  let numerator = 0;
  let denominator = 0;
  for (const point of points) {
    const x = point.temperatureC / xScale - xMean;
    const y = point.biasDps[axis] / yScale - yMean;
    numerator += x * y;
    denominator += x * x;
  }
  return {
    xScale,
    yScale,
    xMean,
    yMean,
    normalizedSlope: minTemp < maxTemp && denominator > 0 ? numerator / denominator : 0,
  };
}

function fitBoundary(
  points: readonly ThermalDumpPoint[],
  axis: 0 | 1 | 2,
  boundary: number,
  low: boolean,
  globalFit: LinearFit,
): LinearFit {
  const selected = points.filter((point) => {
    const distance = low ? point.temperatureC - boundary : boundary - point.temperatureC;
    return distance >= 0 && distance <= BOUNDARY_C;
  });
  return selected.length < 2 ? globalFit : fitLinear(selected, axis);
}

function evaluateMls(points: readonly ThermalDumpPoint[], axis: 0 | 1 | 2, query: number): number {
  const selected: { weight: number; index: number }[] = [];
  let nearestDist = Infinity;
  let nearestIdx = 0;
  for (let index = 0; index < points.length; index++) {
    const distance = Math.abs(points[index].temperatureC - query);
    if (distance < nearestDist) {
      nearestDist = distance;
      nearestIdx = index;
    }
    const scaled = distance / MLS_SCALE_C;
    const weight = 1.0 / (1.0 + scaled * scaled);
    if (weight < MLS_MIN_WEIGHT) continue;
    let insertion = selected.length;
    for (let i = 0; i < selected.length; i++) {
      if (weight > selected[i].weight) {
        insertion = i;
        break;
      }
    }
    if (insertion >= MLS_POINTS) continue;
    selected.splice(insertion, 0, { weight, index });
    if (selected.length > MLS_POINTS) selected.pop();
  }
  if (selected.length === 0) return points[nearestIdx].biasDps[axis];
  if (selected.length === 1) return points[selected[0].index].biasDps[axis];
  let biasScale = 1.0;
  for (const item of selected) {
    biasScale = Math.max(biasScale, Math.abs(points[item.index].biasDps[axis]));
  }
  let sumW = 0;
  let sumWdt = 0;
  let sumWdt2 = 0;
  let sumWb = 0;
  let sumWdtb = 0;
  for (const { weight, index } of selected) {
    const point = points[index];
    const dt = point.temperatureC - query;
    const bias = point.biasDps[axis] / biasScale;
    sumW += weight;
    sumWdt += weight * dt;
    sumWdt2 += weight * dt * dt;
    sumWb += weight * bias;
    sumWdtb += weight * dt * bias;
  }
  const determinant = sumW * sumWdt2 - sumWdt * sumWdt;
  if (Math.abs(determinant) < MLS_SINGULAR) {
    return (sumWb / sumW) * biasScale;
  }
  return ((sumWb * sumWdt2 - sumWdtb * sumWdt) / determinant) * biasScale;
}

function sampleCurve(
  start: number,
  end: number,
  count: number,
  evaluate: (temperature: number) => number,
): ThermalPair[] {
  const out: ThermalPair[] = [];
  for (let index = 0; index < count; index++) {
    const fraction = index / (count - 1);
    const temperature = index === 0
      ? start
      : index + 1 === count
        ? end
        : start * (1.0 - fraction) + end * fraction;
    const bias = evaluate(temperature);
    if (Number.isFinite(temperature) && Number.isFinite(bias)) {
      out.push([temperature, bias]);
    }
  }
  return out;
}

function residualSum(
  points: readonly ThermalDumpPoint[],
  axis: 0 | 1 | 2,
  evaluate: (temperature: number) => number,
): number | null {
  let sum = 0;
  for (const point of points) {
    const residual = evaluate(point.temperatureC) - point.biasDps[axis];
    sum += residual * residual;
  }
  return finiteOrNull(sum);
}

function emptyAxisSnapshot(): ThermalAxisSnapshot {
  return {
    raw: [],
    linear: [],
    mls: [],
    mlsBand: [],
    extrapolationLow: [],
    extrapolationHigh: [],
    statistics: {
      linearSlope: null,
      linearResidualSumSquares: null,
      mlsResidualSumSquares: null,
      adjacentSlopeRange: null,
      biasRange: 0,
    },
  };
}

function analyzeAxis(
  points: readonly ThermalDumpPoint[],
  sorted: readonly ThermalDumpPoint[],
  axis: 0 | 1 | 2,
  minimum: number,
  maximum: number,
): ThermalAxisSnapshot {
  const raw: ThermalPair[] = points.map((point) => [point.temperatureC, point.biasDps[axis]]);
  let minBias = Infinity;
  let maxBias = -Infinity;
  for (const point of points) {
    minBias = Math.min(minBias, point.biasDps[axis]);
    maxBias = Math.max(maxBias, point.biasDps[axis]);
  }
  const biasRange = maxBias - minBias;
  if (points.length < 2) {
    return {
      raw,
      linear: [],
      mls: [],
      mlsBand: [],
      extrapolationLow: [],
      extrapolationHigh: [],
      statistics: {
        linearSlope: null,
        linearResidualSumSquares: null,
        mlsResidualSumSquares: null,
        adjacentSlopeRange: null,
        biasRange,
      },
    };
  }

  const globalFit = fitLinear(points, axis);
  const linearSlope = finiteOrNull((globalFit.normalizedSlope / globalFit.xScale) * globalFit.yScale);
  const linearResidualSumSquares = residualSum(points, axis, (temp) => evalLinear(globalFit, temp));
  const mlsResidualSumSquares = residualSum(points, axis, (temp) => evaluateMls(points, axis, temp));

  let minSlope = Infinity;
  let maxSlope = -Infinity;
  let hasSlope = false;
  for (let i = 0; i + 1 < sorted.length; i++) {
    const dt = sorted[i + 1].temperatureC - sorted[i].temperatureC;
    if (dt === 0) continue;
    const slope = (sorted[i + 1].biasDps[axis] - sorted[i].biasDps[axis]) / dt;
    if (Number.isFinite(slope)) {
      minSlope = Math.min(minSlope, slope);
      maxSlope = Math.max(maxSlope, slope);
      hasSlope = true;
    }
  }

  const linear = sampleCurve(minimum, maximum, INTERIOR_SAMPLES, (temp) => evalLinear(globalFit, temp));
  const mls = sampleCurve(minimum, maximum, INTERIOR_SAMPLES, (temp) => evaluateMls(points, axis, temp));
  const mlsBand = mls.map(([t, y]) => [t, y - BAND_DPS, y + BAND_DPS] as const);
  const leftFit = fitBoundary(points, axis, minimum, true, globalFit);
  const rightFit = fitBoundary(points, axis, maximum, false, globalFit);
  const extrapolationLow = sampleCurve(
    minimum - EXTRAPOLATION_C,
    minimum,
    EXTRAPOLATION_SAMPLES,
    (temp) => evalLinear(leftFit, temp),
  );
  const extrapolationHigh = sampleCurve(
    maximum,
    maximum + EXTRAPOLATION_C,
    EXTRAPOLATION_SAMPLES,
    (temp) => evalLinear(rightFit, temp),
  );

  return {
    raw,
    linear,
    mls,
    mlsBand,
    extrapolationLow,
    extrapolationHigh,
    statistics: {
      linearSlope,
      linearResidualSumSquares,
      mlsResidualSumSquares,
      adjacentSlopeRange: hasSlope ? [minSlope, maxSlope] : null,
      biasRange,
    },
  };
}

/** Parses and analyzes a SlimeNRF `tcal dump` text into plotted curves and statistics. */
export function analyzeThermalDump(text: string): ThermalDumpAnalysisSnapshot {
  const dump = parseThermalDumpText(text);
  if (dump.points.length === 0) {
    return {
      temperatureRangeC: null,
      slotIndices: [],
      axes: [emptyAxisSnapshot(), emptyAxisSnapshot(), emptyAxisSnapshot()],
    };
  }
  let minimum = dump.points[0].temperatureC;
  let maximum = dump.points[0].temperatureC;
  for (const point of dump.points) {
    minimum = Math.min(minimum, point.temperatureC);
    maximum = Math.max(maximum, point.temperatureC);
  }
  const sorted = [...dump.points].sort((a, b) => a.temperatureC - b.temperatureC);
  return {
    temperatureRangeC: [minimum, maximum],
    slotIndices: dump.points.map((point) => point.slotIndex),
    axes: [
      analyzeAxis(dump.points, sorted, 0, minimum, maximum),
      analyzeAxis(dump.points, sorted, 1, minimum, maximum),
      analyzeAxis(dump.points, sorted, 2, minimum, maximum),
    ],
  };
}

function paint() {
  return {
    raw: token("foreground").slice(0, 7),
    surface: token("card").slice(0, 7),
    linear: token("warning-text").slice(0, 7),
    mls: token("primary").slice(0, 7),
    extension: token("muted-foreground").slice(0, 7),
    grid: token("border").slice(0, 7),
  };
}

function plotRange(
  min: number,
  max: number,
  minimumSpan: number,
  halfSpanFactor: number,
): readonly [number, number] {
  const middle = min + (max - min) / 2.0;
  const radius = Math.max(Math.max(max - min, minimumSpan) * halfSpanFactor, Math.abs(middle) * 1e-12);
  return [middle - radius, middle + radius] as const;
}

function exportPlotRange(min: number, max: number, minimumSpan: number): readonly [number, number] {
  return plotRange(min, max, minimumSpan, 0.55);
}

/** Renders a standalone multi-axis SVG document using active semantic theme tokens. */
export function renderThermalDumpSvg(analysis: ThermalDumpAnalysisSnapshot): string {
  if (!analysis.temperatureRangeC) {
    throw new Error("No temperature calibration points to export");
  }
  const c = paint();
  const [min, max] = analysis.temperatureRangeC;
  const first = analysis.axes[0];
  const low = first.extrapolationLow[0]?.[0] ?? min;
  const high = first.extrapolationHigh[first.extrapolationHigh.length - 1]?.[0] ?? max;
  const [left, right] = exportPlotRange(low, high, 1.0);

  let out = `<svg xmlns="http://www.w3.org/2000/svg" width="1440" height="480" viewBox="0 0 1440 480" font-family="sans-serif" font-size="14" fill="${c.raw}">\n`;
  out += "<title>Gyroscope bias by temperature</title>\n";
  out += `<rect width="1440" height="480" fill="${c.surface}"/>\n`;
  out += `<style>.grid{stroke:${c.grid}}.raw{fill:${c.raw};stroke:${c.surface}}.linear{stroke:${c.linear};stroke-dasharray:8 4}.mls{stroke:${c.mls}}.band{fill:${c.mls};fill-opacity:0.18;stroke:${c.mls};stroke-opacity:0.45}.extension{stroke:${c.extension};stroke-dasharray:3 4}polyline{stroke-width:2;fill:none;stroke-linejoin:round;stroke-linecap:round}</style>\n`;
  out += `<text x="30" y="37" font-size="22" font-weight="bold">Gyroscope bias by temperature</text>\n`;
  out += `<circle class="raw" cx="516" cy="31" r="4"/><text x="528" y="36">Raw</text>\n`;

  if (first.mls.length > 0) {
    out += `<polyline class="linear" points="610,31 647,31"/><text x="656" y="36">Global linear</text>\n`;
    out += `<polyline class="mls" points="804,31 841,31"/><text x="850" y="36">Weighted MLS</text>\n`;
    out += `<rect class="band" x="1008" y="24" width="37" height="14"/><text x="1054" y="36">MLS ±0.01 °/s</text>\n`;
    out += `<polyline class="extension" points="1220,31 1257,31"/><text x="1266" y="36">Extrapolation</text>\n`;
  }

  for (let axisIdx = 0; axisIdx < 3; axisIdx++) {
    const axis = analysis.axes[axisIdx];
    const label = AXES[axisIdx];
    const offset = axisIdx * 480;
    out += `<g transform="translate(${offset} 0)"><text x="88" y="88" font-size="18" font-weight="bold">${label} bias (°/s)</text>\n`;

    const curves: readonly (readonly [string, readonly ThermalPair[]])[] = [
      ["extension", axis.extrapolationLow],
      ["extension", axis.extrapolationHigh],
      ["mls", axis.mls],
      ["linear", axis.linear],
    ];
    let minY = Infinity;
    let maxY = -Infinity;
    for (const [, y] of axis.raw) {
      minY = Math.min(minY, y);
      maxY = Math.max(maxY, y);
    }
    for (const [, curve] of curves) {
      for (const [, y] of curve) {
        minY = Math.min(minY, y);
        maxY = Math.max(maxY, y);
      }
    }
    for (const [, lower, upper] of axis.mlsBand) {
      minY = Math.min(minY, lower);
      maxY = Math.max(maxY, upper);
    }
    const [bottom, top] = exportPlotRange(minY, maxY, 2.0 * BAND_DPS);
    const [leftLabel, rightLabel] = formatAxisBounds(left, right);
    const [bottomLabel, topLabel] = formatAxisBounds(bottom, top);
    const xPrecision = axisLabelPrecision(left, right);
    const yPrecision = axisLabelPrecision(bottom, top);
    const x = (t: number) => 88.0 + ((t - left) / (right - left)) * 364.0;
    const y = (b: number) => 392.0 - ((b - bottom) / (top - bottom)) * 280.0;

    for (let i = 0; i <= 4; i++) {
      const fraction = i / 4.0;
      const t = left + fraction * (right - left);
      const b = bottom + fraction * (top - bottom);
      const px = x(t).toFixed(2);
      const py = y(b).toFixed(2);
      const tx = i === 0 ? leftLabel : i === 4 ? rightLabel : formatAxisTick(t, xPrecision);
      const ty = i === 0 ? bottomLabel : i === 4 ? topLabel : formatAxisTick(b, yPrecision);
      out += `<path class="grid" d="M${px} 112v280 M88 ${py}h364"/><text x="${px}" y="416" text-anchor="middle">${tx}</text><text x="78" y="${py}" dy="5" text-anchor="end">${ty}</text>\n`;
    }
    if (axis.mlsBand.length > 0) {
      let points = "";
      for (const [t, lo] of axis.mlsBand) points += `${x(t).toFixed(2)},${y(lo).toFixed(2)} `;
      for (let i = axis.mlsBand.length - 1; i >= 0; i--) {
        const [t, , hi] = axis.mlsBand[i];
        points += `${x(t).toFixed(2)},${y(hi).toFixed(2)} `;
      }
      out += `<polygon class="band" points="${points}"/>\n`;
    }
    for (const [cls, curve] of curves) {
      if (curve.length === 0) continue;
      let points = "";
      for (const [t, b] of curve) points += `${x(t).toFixed(2)},${y(b).toFixed(2)} `;
      out += `<polyline class="${cls}" points="${points}"/>\n`;
    }
    for (let i = 0; i < axis.raw.length; i++) {
      const [t, b] = axis.raw[i];
      const slot = analysis.slotIndices[i] ?? i;
      out += `<circle class="raw" cx="${x(t).toFixed(2)}" cy="${y(b).toFixed(2)}" r="4"><title>Slot ${slot}: ${t} °C, ${b} °/s</title></circle>\n`;
    }
    out += `<text x="270" y="452" text-anchor="middle">Temperature (°C)</text></g>\n`;
  }

  out += "</svg>\n";
  return out;
}

/** Exports an analyzed thermal dump (or raw dump text) to an SVG file via NSH `fs/promises`. */
export async function exportThermalDumpSvg(
  source: ThermalDumpAnalysisSnapshot | string,
  path: string,
): Promise<void> {
  const analysis = typeof source === "string" ? analyzeThermalDump(source) : source;
  const content = renderThermalDumpSvg(analysis);
  await writeFile(path, content);
}

function svgDataUri(width: number, height: number, content: string) {
  const image = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">${content}</svg>`;
  return `data:image/svg+xml,${encodeURIComponent(image)}`;
}

function scale(min: number, max: number, minimumSpan: number) {
  return plotRange(min, max, minimumSpan, 0.5);
}

function bounds(axis: ThermalAxisSnapshot) {
  let left = Infinity;
  let right = -Infinity;
  let bottom = Infinity;
  let top = -Infinity;
  for (const series of [
    axis.raw,
    axis.linear,
    axis.mls,
    axis.mlsBand,
    axis.extrapolationLow,
    axis.extrapolationHigh,
  ]) {
    for (const [t, low, high] of series) {
      left = Math.min(left, t);
      right = Math.max(right, t);
      bottom = Math.min(bottom, low);
      top = Math.max(top, high ?? low);
    }
  }
  return { x: scale(left, right, 1), y: scale(bottom, top, 0.02) };
}

type Domain = { x: readonly [number, number]; y: readonly [number, number] };

function plot(axis: ThermalAxisSnapshot, domain: Domain, width: number) {
  const c = paint();
  const [left, right] = domain.x;
  const [bottom, top] = domain.y;
  const spanX = right - left;
  const spanY = top - bottom;
  const x = (t: number) =>
    (6 + (spanX > 0 ? ((width - 12) * (t - left)) / spanX : (width - 12) / 2)).toFixed(2);
  const y = (bias: number) =>
    (6 + (spanY > 0 ? ((CHART_HEIGHT - 12) * (top - bias)) / spanY : (CHART_HEIGHT - 12) / 2)).toFixed(2);
  const point = (t: number, bias: number) => `${x(t)},${y(bias)} `;

  function line(series: ThermalAxisSnapshot["raw"], color: string, dash = "none") {
    if (!series.length) return "";
    const [t, bias] = series[0];
    if (series.length === 1) return `<circle cx="${x(t)}" cy="${y(bias)}" r="2.5" fill="${color}"/>`;
    let points = "";
    for (const [pt, pb] of series) points += point(pt, pb);
    return `<polyline points="${points}" fill="none" stroke="${color}" stroke-width="2" stroke-linejoin="round" stroke-dasharray="${dash}"/>`;
  }

  let content = "";
  for (let i = 0; i <= 4; i++) {
    content += `<path d="M6 ${6 + ((CHART_HEIGHT - 12) * i) / 4}H${width - 6} M${6 + ((width - 12) * i) / 4} 6V${CHART_HEIGHT - 6}" stroke="${c.grid}"/>`;
  }
  const band = axis.mlsBand;
  if (band.length) {
    let points = "";
    for (const [t, low] of band) points += point(t, low);
    for (let i = band.length - 1; i >= 0; i--) points += point(band[i][0], band[i][2]);
    content += `<polygon points="${points}" fill="${c.mls}" fill-opacity="0.18" stroke="${c.mls}" stroke-opacity="0.45" stroke-width="${band.length === 1 ? 5 : 1}"/>`;
  }
  content += line(axis.extrapolationLow, c.extension, "3 4")
    + line(axis.extrapolationHigh, c.extension, "3 4");
  content += line(axis.mls, c.mls) + line(axis.linear, c.linear, "9 5");
  for (const [t, bias] of axis.raw) {
    content += `<circle cx="${x(t)}" cy="${y(bias)}" r="3.5" fill="${c.raw}" stroke="${c.surface}"/>`;
  }
  return svgDataUri(width, CHART_HEIGHT, content);
}

/** Renders the inline preview SVG data URI for one thermal axis. */
export function renderThermalAxisPreviewSvg(axis: ThermalAxisSnapshot, width = 400): string {
  return plot(axis, bounds(axis), width);
}

function formatCompact(value: number, precision: number): string {
  if (!Number.isFinite(value)) return String(value);
  const numeric = Number(value.toPrecision(precision));
  return Object.is(numeric, -0) ? "0" : String(numeric);
}

function axisLabelPrecision(min: number, max: number): number | null {
  if (min === max || !Number.isFinite(min) || !Number.isFinite(max)) return 5;
  if (formatCompact(min, 5) !== formatCompact(max, 5)) return 5;
  for (let p = 6; p <= 17; p++) {
    if (formatCompact(min, p) !== formatCompact(max, p)) return p;
  }
  return null;
}

function formatAxisTick(value: number, precision: number | null): string {
  return precision === null ? String(value) : formatCompact(value, precision);
}

/**
 * Formats an axis `[min, max]` bound pair so non-degenerate ranges always
 * display two distinct labels, escalating precision when 5-digit formatting
 * collapses extreme values together.
 */
export function formatAxisBounds(min: number, max: number): readonly [string, string] {
  const precision = axisLabelPrecision(min, max);
  return [formatAxisTick(min, precision), formatAxisTick(max, precision)] as const;
}

function formatNumber(n: number | null) {
  return n === null ? "—" : formatCompact(n, 5);
}

function AxisPlot(props: { axis: ThermalAxisSnapshot; name: string; t: PluginTranslate }) {
  const width = signal(400);
  const domain = computed(() => bounds(props.axis));
  const yBounds = computed(() => formatAxisBounds(domain().y[0], domain().y[1]));
  const xBounds = computed(() => formatAxisBounds(domain().x[0], domain().x[1]));
  const image = computed(() => plot(props.axis, domain(), width()));
  const label = computed(() => props.t("devices-cal-curve-axis", { axis: props.name }));
  const stats = () => props.axis.statistics;
  const slug = () => props.name.toLowerCase();
  return (
    <View class="gap-2">
      <Text class="font-medium text-foreground" style={typeSmStyle()}>{label()}</Text>
      <View class="flex-row gap-2">
        <View class="justify-between items-end" style={{ height: CHART_HEIGHT }}>
          <Text testID={`cal-curve-${slug()}-y-max`} class="text-muted-foreground" style={typeXsStyle()}>{yBounds()[1]}</Text>
          <Text class="text-muted-foreground" style={typeXsStyle()}>°/s</Text>
          <Text testID={`cal-curve-${slug()}-y-min`} class="text-muted-foreground" style={typeXsStyle()}>{yBounds()[0]}</Text>
        </View>
        <View
          class="flex-1 min-w-0"
          onLayout={(event) => width.set(Math.max(16, Math.round(event.bounds.size.width)))}
        >
          <Image
            testID={`cal-curve-${slug()}`}
            role="image"
            accessibilityLabel={label()}
            src={image()}
            class="w-full"
            style={{ height: CHART_HEIGHT, objectFit: "fill" }}
          />
          <View class="flex-row justify-between">
            <Text testID={`cal-curve-${slug()}-x-min`} class="text-muted-foreground" style={typeXsStyle()}>{xBounds()[0]}</Text>
            <Text class="text-muted-foreground" style={typeXsStyle()}>°C</Text>
            <Text testID={`cal-curve-${slug()}-x-max`} class="text-muted-foreground" style={typeXsStyle()}>{xBounds()[1]}</Text>
          </View>
        </View>
      </View>
      <View class="flex-row flex-wrap gap-x-4 gap-y-1">
        <Text class="text-muted-foreground" style={typeXsStyle()}>
          {props.t("devices-cal-curve-slope", { value: formatNumber(stats().linearSlope) })}
        </Text>
        <Text class="text-muted-foreground" style={typeXsStyle()}>
          {props.t("devices-cal-curve-linear-error", { value: formatNumber(stats().linearResidualSumSquares) })}
        </Text>
        <Text class="text-muted-foreground" style={typeXsStyle()}>
          {props.t("devices-cal-curve-mls-error", { value: formatNumber(stats().mlsResidualSumSquares) })}
        </Text>
        <Text class="text-muted-foreground" style={typeXsStyle()}>
          {props.t("devices-cal-curve-bias", { value: formatNumber(stats().biasRange) })}
        </Text>
      </View>
    </View>
  );
}

export function ThermalCurveChart(props: ThermalCurveChartProps) {
  const { Button } = props.ui;
  const exporting = signal(false);
  const failed = signal(false);
  const range = computed(() =>
    props.analysis.slotIndices.length && props.analysis.axes.some((axis) => axis.raw.length)
      ? props.analysis.temperatureRangeC
      : null,
  );
  const legend = computed(() => {
    const c = paint();
    const series = props.analysis.axes;
    const entries: [string, string][] = [
      ["devices-cal-curve-raw", `<circle cx="12" cy="6" r="3.5" fill="${c.raw}"/>`],
    ];
    if (series.some((axis) => axis.linear.length)) {
      entries.push([
        "devices-cal-curve-linear",
        `<path d="M0 6H24" stroke="${c.linear}" stroke-width="2" stroke-dasharray="9 5"/>`,
      ]);
    }
    if (series.some((axis) => axis.mls.length)) {
      entries.push([
        "devices-cal-curve-mls",
        `<rect width="24" height="12" fill="${c.mls}" fill-opacity="0.18"/><path d="M0 6H24" stroke="${c.mls}" stroke-width="2"/>`,
      ]);
    }
    if (series.some((axis) => axis.extrapolationLow.length || axis.extrapolationHigh.length)) {
      entries.push([
        "devices-cal-curve-extension",
        `<path d="M0 6H24" stroke="${c.extension}" stroke-width="2" stroke-dasharray="3 4"/>`,
      ]);
    }
    return entries;
  });

  async function exportSvg() {
    if (props.disabled || exporting() || !props.onExportSvg) return;
    exporting.set(true);
    failed.set(false);
    try {
      await props.onExportSvg();
    } catch {
      failed.set(true);
    } finally {
      exporting.set(false);
    }
  }

  return (
    <If
      when={range()}
      else={
        <Text class="text-muted-foreground" style={typeSmStyle()}>
          {props.t("devices-cal-curve-empty")}
        </Text>
      }
    >
      {(temperatures) => (
        <View class="gap-4">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="font-medium text-foreground" style={typeSmStyle()}>
              {props.t("devices-cal-curve-summary", {
                min: temperatures()[0],
                max: temperatures()[1],
                count: props.analysis.slotIndices.length,
              })}
            </Text>
            <If when={props.onExportSvg !== undefined}>
              <Button
                testID="cal-export-svg"
                size="sm"
                class="pointer-coarse:min-h-12"
                icon="download"
                disabled={props.disabled}
                busy={exporting()}
                onPress={exportSvg}
                label={props.t("devices-cal-export-svg")}
              />
            </If>
          </View>
          <If when={failed()}>
            <Text class="text-destructive" style={typeSmStyle()}>
              {props.t("devices-cal-curve-export-error")}
            </Text>
          </If>
          <View class="flex-row flex-wrap gap-x-4 gap-y-1">
            <Each of={legend()} key={(entry) => entry[0]}>
              {(entry) => (
                <View class="flex-row items-center gap-1">
                  <Image src={svgDataUri(24, 12, entry()[1])} style={{ width: 24, height: 12 }} accessible={false} />
                  <Text class="text-foreground" style={typeXsStyle()}>{props.t(entry()[0])}</Text>
                </View>
              )}
            </Each>
          </View>
          <Each of={AXES} key={(axis) => axis}>
            {(axis, index) => (
              <If when={props.analysis.axes[index()].raw.length > 0}>
                <AxisPlot axis={props.analysis.axes[index()]} name={axis()} t={props.t} />
              </If>
            )}
          </Each>
        </View>
      )}
    </If>
  );
}
