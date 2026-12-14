// GIL Companion — 공용 UI bundle.
//
// 계보: Codex Plugin UI 시제품(`widget.html`, 2026-09-08 §9.2 실측)의 색·타이포·detail
// panel·상태 바를 출발점으로 삼았다. Graph 표현은 2026-09-11 판독 검토로 확정된
// **Step 중심 DAG**(Host UI Model §6.1)로 갈아 끼웠다.
//
// # 이 파일이 아는 것과 모르는 것
//
//   안다   canonical MonitorViewV1 · NodeDetailV1 (§3 · §7)
//   안다   window.GIL_HOST 라는 작은 문 하나
//   모른다 Tauri · Codex · browser · 파일 경로 · port · 어떤 transport
//
// # 사실을 다시 계산하지 않는다
//
// 부모·형제·revisit·현재 위치·요약·순서는 전부 View 가 말한 그대로 쓴다. 좌표와 접힘은
// **여기서만** 계산하고 wire 로 돌려보내지 않는다(§6 · §12-8).

import {
  place, projectSelection, revisitRoute, radiusOf, cycleBounds, horizontalEdge, horizontalCard,
  cardArrow, ROW_H, NODE_R, SELECTED_NODE_R, BOX_W,
} from "./layout.js";
import { cycleReportDetail } from './cycle-report.js';
import { clampZoom, stepZoom, zoomAround, minimapFrame, minimapViewport, scrollToMinimapPoint, minimapNeeded }
  from './viewport.mjs';
import { progressTracker, progressSummary } from './progress.mjs';
import { chainLine, chainContrast, chainListEntries, chainDetail } from './chain.mjs';
import { t, setLocale, localeChosen, applyStaticText } from './locale.js';
import { hasSelf, axisOf, cardLines as selfCardLines, nodeLabel as selfNodeLabel, poolModel, changedItems } from './self.mjs';

const observeProgress = progressTracker();

const SUPPORTED_SCHEMA = 1;

// The MCP App chooses the language from its Host context before importing this module. A window
// without such a Host (the native Companion, the fixture page) follows the browser's own language.
if (!localeChosen()) setLocale(typeof navigator !== "undefined" ? navigator.language : null);
applyStaticText(document);

const root = document.getElementById("gil-companion");
const el = (name) => root.querySelector(name);
const scopeSelect = el(".scope select");
const notice = el(".notice");
const intro = el(".intro");
const map = el(".map");
const stale = el(".stale");
const emptyState = el(".empty");
const working = el(".working");
const introSection = el(".intro");
const mapSection = el(".map");
const openButton = el(".scope .open");
const refreshButton = el(".scope .refresh");
const forgetButton = el(".scope .forget");
const connectHostButtons = Array.from(root.querySelectorAll(".scope .connect-host"));
const updateButton = el(".scope .update");
const runtimeStatus = el(".title .runtime");
const settingsSay = el(".settings-say");
const stage = el(".stage");
const viewport = el(".map .viewport");
const zoomBox = el(".map .zoom");
const minimap = el(".map .minimap");
const zoomInButton = el(".zoom-tools .zoom-in");
const zoomOutButton = el(".zoom-tools .zoom-out");
const zoomResetButton = el(".zoom-tools .zoom-reset");
const wires = el(".stage .wires");
const layer = el(".stage .layer");
const cardLayer = el(".stage .cards");
const detail = el(".detail");
const status = el(".status span");
// Chain — the larger unit of work. Empty and hidden for a record without Chains (format 4/5).
const chainNow = el(".chain-now");
const chainContrastLine = el(".chain-contrast");
const chainList = el(".chain-list");
const chainEntries = el(".chain-entries");
// The self axis — shown only for a project that keeps a self pool (formats 12–15).
const selfAxis = el(".self-axis");
const axisSelect = el("#axis");
const selfPool = el(".self-pool");
const selfBody = el(".self-body");
// Which versions the graph shows. A presentation choice of this window, like the orientation: it
// never reaches `.gil` and survives a Project switch.
let axis = "both";
axisSelect.addEventListener("change", () => {
  axis = axisOf(axisSelect.value);
  if (current) { renderSelf(); renderGraph(); }
});

// ── presentation state ──────────────────────────────────────────────
//
// **scope 마다 따로 산다.** Project 를 바꾸면 이전 Project 의 선택·접힘·상세가 현재 화면에
// 섞일 길이 없다. `.gil` 에 쓰지 않고 이 창이 사는 동안만 산다(§6 · §6.1-10).
const seats = new Map();
const seatOf = (scopeId) => {
  if (!seats.has(scopeId)) {
    seats.set(scopeId, { selectedStep: null, selectedCycle: null, selectedChain: null, collapsed: new Set(), detail: null });
  }
  return seats.get(scopeId);
};

let current = null; // { scopeId, view, seat, plan }
let orientation = "vertical"; // presentation only; native defaults remain unchanged
let detailRequest = 0;
let noticeOwner = null;

/** Host 가 준 거절의 **종류**를 사람의 말로.
 *
 * 글을 뜯어 뜻을 짐작하지 않는다 — `code` 가 갈래를 정하고, Host 가 함께 준 한 줄은
 * **글자 그대로** 덧붙일 뿐이다(§9.1.1-7 · §10). 모르는 code 는 지어내지 않고 그대로 보인다. */
// Known refusal codes have a sentence in every language table (ui.refusal.<code>).
const refusalText = (code) => {
  if (!code) return null;
  const key = `ui.refusal.${code}`;
  const found = t(key);
  return found === key ? null : found;
};
const why = (error) => {
  const code = error && error.code;
  const known = refusalText(code);
  const said = error && error.said ? error.said : (error && error.message) || String(error);
  if (known) return `${known} — ${said}`;
  return code ? `${code} — ${said}` : said;
};

const say = (message, owner = null) => {
  noticeOwner = owner;
  notice.textContent = message;
  notice.dataset.shown = "true";
};

// ── 지금 무엇을 기다리는가 ──────────────────────────────────────────
//
// 기다리는 일은 **셋뿐**이고, 셋 다 창을 멈추지 않는다(Rust 쪽이 event loop 밖에서 한다).
// 그래도 사람은 무엇을 기다리는지 알아야 한다 — 아무 말 없이 멈춰 보이는 화면과 「읽는
// 중」이라고 적힌 화면은 다른 것이다.
//
// **Graph 를 지우지 않는다.** 진행 줄은 위에 한 줄로 서고, 아래는 마지막으로 검증된
// 화면 그대로다.
/** 중복 눌림만 그 손잡이로 막는다. 창 전체를 잠그지 않는다. */
const busyOn = (what, button) => {
  working.textContent = t(`ui.working.${what}`);
  working.dataset.shown = "true";
  if (button) button.disabled = true;
};
/** **어떤 길로 끝나든 반드시 걷힌다** — 됐든, 취소됐든, 실패했든. */
const busyOff = (button) => {
  working.textContent = "";
  working.dataset.shown = "false";
  if (button) button.disabled = false;
};
const clearNotice = () => {
  notice.dataset.shown = "false";
  noticeOwner = null;
};
const text = (value) => (value === null || value === undefined ? "" : String(value));

// ── 사람이 읽는 낱말 ────────────────────────────────────────────────
// Closed vocabularies are spoken from the language tables: ui.cycle.*, ui.step.*, ui.relation.*,
// ui.world.*. An unknown word is shown as it came; nothing is invented for it.
const CYCLE_KIND = "ui.cycle", STEP_KIND = "ui.step", RELATION = "ui.relation", WORLD = "ui.world";
const word = (prefix, value) => {
  if (value === null || value === undefined || value === "") return "";
  const key = `${prefix}.${value}`;
  const found = t(key);
  return found === key ? text(value) : found;
};
const cycleName = (ref, kind) => `${word(CYCLE_KIND, kind)} ${text(ref).split(":").pop()}`;
const shortId = (ref) => text(ref).split(":").pop();
const WORLD_KINDS = new Set(["survey", "explore"]);

const cycleOf = (cycleRef) =>
  current.view.timeline.find((one) => one.cycle_ref === cycleRef) || null;
const cycleOfStep = (stepRef) =>
  (current.view.timeline.find((one) => one.steps.some((s) => s.step_ref === stepRef)) || {})
    .cycle_ref || null;

// ── 그린다 ──────────────────────────────────────────────────────────

function svg(name, attrs) {
  const node = document.createElementNS("http://www.w3.org/2000/svg", name);
  for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, value);
  return node;
}

/** 생성 edge — 같은 열이면 곧은 수직선, 열이 다르면 출발점에서 **오른쪽으로** 짧게 갈라진다.
 *
 *  형제는 언제나 오른쪽의 새 열을 받으므로(`columns()`) `to.x > from.x` 가 늘 참이다.
 *  왼쪽의 빈 열을 되쓰지 않는다 — 그러면 갈라짐이 되돌아감처럼 읽힌다(§6.1-3 · §12-19). */
function growPath(from, to) {
  if (from.col === to.col) {
    return `M ${from.x} ${from.y + NODE_R} L ${to.x} ${to.y - NODE_R}`;
  }
  // 출발점 바로 아래에서 옆으로 갈라진 뒤, 새 열을 따라 내려간다. 크게 휘지 않는다.
  const turn = from.y + Math.min(14, ROW_H / 2);
  return (
    `M ${from.x} ${from.y + NODE_R} L ${from.x} ${turn} ` +
    `L ${to.x} ${turn} L ${to.x} ${to.y - NODE_R}`
  );
}

/** 화살촉의 길이 — 선은 여기까지만 오고 나머지를 삼각형이 채운다. */
const HEAD = 8;

/**
 * 되돌아감 — **왼쪽으로** 나가 전용 gutter 를 타고 목표의 왼쪽 가장자리에 닿는다.
 *
 * 길은 `revisitRoute()` 가 정한다. 여기서는 그 네 점을 선으로 잇기만 한다.
 */
function revisitPath(route, from, to) {
  const stop = route.land - route.approach * HEAD; // 화살촉이 설 자리를 비워 둔다
  return (
    `M ${route.exit} ${from.y} L ${route.corridor} ${from.y} ` +
    `L ${route.corridor} ${to.y} L ${stop} ${to.y}`
  );
}

/** 화살촉 — 꼭짓점이 목표에 닿고, 진입 방향을 그대로 가리킨다. */
function revisitHead(route, to) {
  const back = -route.approach * HEAD;
  return `M ${route.land} ${to.y} l ${back} -4.5 l 0 9 z`;
}

function drawEdges() {
  wires.innerHTML = "";
  wires.setAttribute("viewBox", `0 0 ${current.plan.width} ${current.plan.height}`);
  wires.setAttribute("width", current.plan.width);
  wires.setAttribute("height", current.plan.height);
  for (const edge of current.plan.edges) {
    if (current.plan.orientation === "horizontal") {
      const route = horizontalEdge(edge, current.seat.selectedStep);
      const d = route.points.map(([x, y], i) => `${i ? "L" : "M"} ${x} ${y}`).join(" ");
      wires.appendChild(svg("path", { class: `edge ${edge.kind}`, d }));
      if (route.tip) wires.appendChild(svg("path", { class: "head revisit",
        d: `M ${route.tip[0]} ${route.tip[1]} l -4.5 -${HEAD} l 9 0 z` }));
      continue;
    }
    if (edge.kind === "grow") {
      wires.appendChild(svg("path", { class: "edge grow", d: growPath(edge.from, edge.to) }));
    } else {
      const route = revisitRoute(edge);
      wires.appendChild(
        svg("path", { class: "edge revisit", d: revisitPath(route, edge.from, edge.to) }),
      );
      wires.appendChild(
        svg("path", { class: "head revisit", d: revisitHead(route, edge.to) }),
      );
    }
  }
}

function drawCycles() {
  for (const cycle of current.plan.cycles) {
    if (cycle.collapsed) continue;
    const bounds = cycleBounds(current.plan, cycle);
    if (!bounds) continue;
    const box = document.createElement("div");
    // The report hit area sits behind Step nodes; folding is a separate control.
    box.className = "bound";
    box.dataset.cycle = cycle.ref;
    box.dataset.relation = cycle.relation;
    box.dataset.kind = text(cycle.kind);
    box.style.left = `${bounds.x}px`;
    box.style.top = `${bounds.y}px`;
    box.style.width = `${bounds.width}px`;
    box.style.height = `${bounds.height}px`;
    const report = document.createElement('button');
    report.type = 'button';
    report.className = 'cycle-report-hit';
    report.setAttribute('aria-label', t('ui.cycle_report_aria', { cycle: cycleName(cycle.ref, cycle.kind) }));
    report.setAttribute('aria-selected', String(current.seat.selectedCycle === cycle.ref));
    report.onclick = () => selectCycle(cycle.ref);
    box.appendChild(report);
    const name = document.createElement("span");
    name.className = "bound-name";
    name.textContent = shortId(cycle.ref);
    name.title = cycleName(cycle.ref, cycle.kind);
    box.appendChild(name);
    // Survey and Explore (world-first add-on) carry their kind on the boundary itself: the two
    // read the world before the plan and are not mistaken for an Interview or an Experiment. The
    // boundary is too narrow for a second word beside the id, so the kind runs down its outer edge.
    if (WORLD_KINDS.has(cycle.kind)) {
      const tag = document.createElement("span");
      tag.className = "bound-kind";
      tag.setAttribute("aria-hidden", "true");
      tag.textContent = word(CYCLE_KIND, cycle.kind);
      box.appendChild(tag);
    }

    // 접기 control — 누를 수 있는 자리만 pointer event 를 되살린다.
    const fold = document.createElement("button");
    fold.type = "button";
    fold.className = "fold";
    fold.textContent = "−";
    fold.setAttribute("aria-expanded", "true");
    fold.setAttribute(
      "aria-label",
      t('ui.fold_aria', { cycle: cycleName(cycle.ref, cycle.kind), n: cycle.toRow - cycle.fromRow + 1 }),
    );
    fold.onclick = (event) => {
      event.stopPropagation();
      collapseCycle(cycle.ref);
    };
    box.appendChild(fold);
    layer.appendChild(box);
  }
}

function drawNodes() {
  const seat = current.seat;
  for (const node of current.plan.nodes) {
    const button = document.createElement("button");
    button.type = "button";
    button.style.left = `${node.x}px`;
    button.style.top = `${node.y}px`;
    if (node.kind === "cycle") {
      const one = cycleOf(node.ref);
      button.className = "node cycle";
      button.dataset.cycle = node.ref;
      button.dataset.kind = text(node.cycleKind);
      button.textContent = shortId(node.ref);
      button.setAttribute("aria-expanded", "false");
      button.setAttribute(
        "aria-label",
        t('ui.collapsed_aria', { cycle: cycleName(node.ref, node.cycleKind), n: node.stepCount }),
      );
      button.dataset.verdict = one && one.report ? one.report.verdict : "";
      button.onclick = () => expandCycle(node.ref);
    } else {
      button.className = "node step";
      button.dataset.step = node.ref;
      button.dataset.kind = node.stepKind;
      button.dataset.here = String(node.here);
      const visuals = visualBadge(node.visuals);
      if (visuals) { button.dataset.visuals = node.visuals.state; button.dataset.visualCount = visuals.count; }
      // The recorded end result of the Step's Will. The mark is a label of the record, not a
      // verdict: the reason is the Step's Report. Nothing is drawn when the record has none.
      const ended = willEndLabel(node.willEnd);
      if (ended) button.dataset.willEnd = node.willEnd;
      // The two halves of a Step on a self project: what its close did to the self (top) and
      // whether the world got a new version (bottom). Only what was recorded is filled.
      let halves = "";
      if (hasSelf(current.view)) {
        const step = stepOf(node.ref, node.cycleRef);
        button.dataset.selfChanged = String(Boolean(step && step.self_change));
        button.dataset.worldChanged = String(Boolean(step && step.world_snapshot_ref));
        const said = step ? selfNodeLabel(step) : "";
        if (said) halves = ` · ${said}`;
      }
      button.setAttribute(
        "aria-label",
        `${word(STEP_KIND, node.stepKind)} · ${node.ref}` +
          `${node.here ? t('ui.here') : ""}${node.summary ? ` · ${node.summary}` : ""}${visuals ? ` · ${visuals.label}` : ""}${ended ? ` · ${ended}` : ""}${halves}`,
      );
      button.onclick = () => selectStep(node.ref);
    }
    const chosen = node.ref === seat.selectedCycle || seat.selectedStep &&
      (node.ref === seat.selectedStep ||
        (node.kind === "cycle" && node.ref === cycleOfStep(seat.selectedStep)));
    button.setAttribute("aria-selected", String(Boolean(chosen)));
    layer.appendChild(button);
  }
}

/** 기록된 선언만 말한다. 선언이 없는 Report 는 배지도 없다 — 「없음」을 지어내지 않는다. */
/** Words for a Step whose Will has a recorded end result; null when the record carries none. */
export function willEndLabel(willEnd) {
  if (willEnd === 'unachieved') return t('ui.will_unachieved');
  if (willEnd === 'achieved') return t('ui.will_achieved');
  return null;
}

export function visualBadge(visuals) {
  if (!visuals || typeof visuals !== 'object') return null;
  if (visuals.state === 'attached' || visuals.state === 'references') {
    const count = Number.isInteger(visuals.count) ? visuals.count : 0;
    return count > 0 ? { count: String(count), label: t('ui.visuals_n', { n: count }) } : null;
  }
  if (visuals.state === 'not_needed') return { count: '0', label: t('ui.visuals_none') };
  if (visuals.state === 'missing') return { count: String(visuals.count || 0), label: t('ui.visuals_missing', { attached: visuals.count ? t('ui.visuals_missing_attached', { n: visuals.count }) : '' }) };
  return null;
}

/** Fade the whole arrow once: overlapping paint must not darken its joint. */
function drawCardArrow(arrow, from, tip) {
  const { shaft, head } = cardArrow(from, tip);
  const group = svg("g", { class: "card-indicator" });
  group.appendChild(svg("path", { class: "lead",
    d: `M ${shaft[0].join(" ")} L ${shaft[1].join(" ")}` }));
  group.appendChild(svg("path", { class: "lead-head",
    d: `M ${head[0].join(" ")} L ${head[1].join(" ")} L ${head[2].join(" ")} Z` }));
  arrow.appendChild(group);
}

/** 고른 node 옆의 짧은 요약 카드와, 그 둘을 잇는 굵고 반투명한 화살표. */
function drawCard() {
  cardLayer.innerHTML = "";
  fitStage(current.plan.width, current.plan.height);
  const seat = current.seat;
  if (!seat.selectedStep && !seat.selectedCycle) return;
  let anchor = seat.selectedCycle
    ? current.plan.nodes.find(n => n.kind === 'cycle' && n.ref === seat.selectedCycle)
    : projectSelection(current.plan, seat.selectedStep, cycleOfStep(seat.selectedStep));
  if (!anchor && seat.selectedCycle) {
    const cycle = current.plan.cycles.find(c => c.ref === seat.selectedCycle);
    const bounds = cycle && cycleBounds(current.plan, cycle);
    if (bounds) anchor = {kind:'boundary', x:bounds.x + bounds.width / 2,
      y:bounds.y + bounds.height, right:bounds.x + bounds.width};
  }
  if (!anchor) return;

  const card = document.createElement("div");
  card.className = "card"; // pointer-events 는 CSS 가 꺼 둔다(§6.1-6).
  const folded = anchor.kind === "cycle";
  const anchorRadius = anchor.kind === 'boundary' ? 0 : folded ? radiusOf(anchor) : SELECTED_NODE_R;
  const stepCycle = seat.selectedCycle || cycleOfStep(seat.selectedStep);
  const one = cycleOf(stepCycle);
  const step = one && one.steps.find((s) => s.step_ref === seat.selectedStep);
  const head = document.createElement("small");
  head.textContent = folded
    ? t('ui.card_collapsed', { cycle: cycleName(stepCycle, one ? one.kind : "") })
    : `${cycleName(stepCycle, one ? one.kind : "")} · ${word(RELATION, one ? one.relation_to_current : "")}`;
  const name = document.createElement("b");
  name.textContent = step ? `${word(STEP_KIND, step.kind)} · ${seat.selectedStep}` : seat.selectedStep;
  const said = document.createElement("p");
  said.textContent = step && step.summary
    ? step.summary
    : folded
      ? t('ui.card_in_collapsed')
      : t('ui.card_no_summary');
  let badge = step ? visualBadge(step.visuals) : null;
  if (seat.selectedCycle) {
    head.textContent = `${cycleName(stepCycle, one.kind)} · ${one.state === 'open' ? t('ui.in_progress') : t('ui.closed')}`;
    name.textContent = t('ui.card_cycle_report', { cycle: stepCycle });
    said.textContent = one.report?.handoff_summary || t('ui.card_no_report');
    badge = one.report ? visualBadge(one.report.visuals) : null;
  }
  card.append(head, name, said);
  if (step && !seat.selectedCycle && hasSelf(current.view)) {
    const [selfLine, worldLine] = selfCardLines(step);
    const top = document.createElement("p");
    top.className = "card-self";
    top.textContent = selfLine;
    const bottom = document.createElement("p");
    bottom.className = "card-world";
    bottom.textContent = worldLine;
    if (axis !== "world") card.append(top);
    if (axis !== "self") card.append(bottom);
  }
  // Only the unachieved end is called out on the card; an achieved one needs no extra line.
  if (step && !seat.selectedCycle && step.will_end === 'unachieved') {
    const ended = document.createElement("p");
    ended.className = "card-will-end";
    ended.textContent = t('ui.card_will_unachieved');
    card.append(ended);
  }
  if (badge) {
    const visuals = document.createElement("p");
    visuals.className = "card-visuals";
    visuals.textContent = badge.label;
    card.append(visuals);
  }
  cardLayer.appendChild(card);

  if (current.plan.orientation === "horizontal") {
    const cardW = card.offsetWidth || 186, cardH = card.offsetHeight || 70;
    const { x, y } = horizontalCard(current.plan, anchor, cardW, cardH);
    card.style.left = `${x}px`;
    card.style.top = `${y}px`;
    const width = Math.max(current.plan.width, x + cardW + 8);
    const height = Math.max(current.plan.height, y + cardH + 8);
    fitStage(width, height);
    const tipX = Math.max(x + 10, Math.min(anchor.x, x + cardW - 10));
    const tipY = y - 5;
    const arrow = svg("svg", { class: "arrow", viewBox: `0 0 ${width} ${height}`, width, height });
    drawCardArrow(arrow, [anchor.x, anchor.y + anchorRadius], [tipX, tipY]);
    cardLayer.appendChild(arrow);
    return;
  }

  // **언제나 오른쪽이다.** 창이 좁다고 왼쪽으로 뒤집으면 카드가 Graph 를 덮는다. 방향을
  // 바꾸는 대신 무대를 넓히고, 화면 밖으로 나가면 `revealSelection()` 이 굴려서 보여 준다
  // — 생성 edge·되돌아감과 같은 원칙이다(§6.1-3 · §6.1-4).
  const cardW = card.offsetWidth || 190;
  // 경계 상자와 그 오른쪽 위의 접기 control 을 지나서 놓는다.
  const gap = BOX_W / 2 + 30;
  const x = anchor.right ? anchor.right + 30 : anchor.x + gap;
  const y = Math.max(4, anchor.y - card.offsetHeight / 2);
  card.style.left = `${x}px`;
  card.style.top = `${y}px`;
  // 카드가 설 자리까지 무대가 지닌다 — 그래야 잘리지 않고 스크롤로 닿는다. 높이도 같다:
  // 작은 Graph 옆의 긴 카드(자아·세계 줄)가 아래에서 잘리지 않는다.
  const stageH = Math.max(current.plan.height, y + card.offsetHeight + 8);
  fitStage(Math.max(current.plan.width, x + cardW + 8), stageH);

  // 화살표는 node 중심에서 카드의 가까운 모서리로. **화살촉은 언제나 카드 쪽이다.**
  const arrow = svg("svg", { class: "arrow" });
  const reach = x + cardW + 8;
  arrow.setAttribute("viewBox", `0 0 ${reach} ${stageH}`);
  arrow.setAttribute("width", reach);
  arrow.setAttribute("height", stageH);
  const tipX = x - 5;
  const fromX = anchor.right || anchor.x + anchorRadius;
  const midY = y + card.offsetHeight / 2;
  drawCardArrow(arrow, [fromX, anchor.y], [tipX, midY]);
  cardLayer.appendChild(arrow);
}

/** 다시 그리기 직전, 사람이 서 있던 자리. DOM 이 통째로 바뀌어도 돌려주기 위해서다. */
function whereTheyStood() {
  const held = document.activeElement;
  if (!held || !layer.contains(held)) return null;
  const bound = held.closest(".bound");
  return {
    step: held.dataset.step || null,
    // 접기 control 에는 주소가 없다 — 그것을 담은 **상자**가 지니고 있다.
    cycle: held.dataset.cycle || (bound ? bound.dataset.cycle : null),
    fold: held.classList.contains("fold"),
  };
}

/**
 * 그 자리를 돌려준다.
 *
 * 키보드만 쓰는 사람에게 이것이 없으면, 누를 때마다 focus 가 `<body>` 로 떨어져 처음부터
 * 다시 tab 해야 한다. 고른 Step 이 접혀 사라졌으면 그 Cycle 의 원이, 접힌 원을 폈으면 그
 * Cycle 의 접기 control 이 같은 자리를 잇는다.
 *
 * 스크롤은 건드리지 않는다(`preventScroll`) — 최소 이동은 `revealSelection()` 의 몫이다.
 */
function giveBackTheirPlace(stood) {
  if (!stood) return;
  const pick = (selector) => layer.querySelector(selector);
  let seat = null;
  if (stood.fold && stood.cycle) {
    seat = pick(`.bound[data-cycle="${CSS.escape(stood.cycle)}"] .fold`) ||
      pick(`.node.cycle[data-cycle="${CSS.escape(stood.cycle)}"]`);
  } else if (stood.step) {
    seat = pick(`[data-step="${CSS.escape(stood.step)}"]`);
    if (!seat) {
      const home = cycleOfStep(stood.step);
      if (home) seat = pick(`.node.cycle[data-cycle="${CSS.escape(home)}"]`);
    }
  } else if (stood.cycle) {
    seat = pick(`.node.cycle[data-cycle="${CSS.escape(stood.cycle)}"]`) ||
      pick(`.bound[data-cycle="${CSS.escape(stood.cycle)}"] .cycle-report-hit`);
  }
  if (seat) seat.focus({ preventScroll: true });
}

/** 한 축에서 **최소로** 움직일 거리. 이미 다 보이면 있던 자리를 그대로 돌려준다. */
function leastScroll(start, end, at, room) {
  if (end - start >= room) return start;   // 창보다 크면 앞쪽(=node 쪽)을 보인다
  if (start < at) return start;            // 위·왼쪽으로 벗어났다
  if (end > at + room) return end - room;  // 아래·오른쪽으로 벗어났다
  return at;                               // 이미 보인다 — **건드리지 않는다**
}

/**
 * 고른 자리와 그 요약 카드가 **함께** 보이게 최소 거리만 굴린다(§6.1-6).
 *
 * 이미 둘 다 보이면 scroll 을 바꾸지 않는다. 사람이 직접 누른 node 는 이미 보이는 자리라
 * 화면이 튀지 않는다. focus 도 건드리지 않는다 — `scrollLeft`·`scrollTop` 만 옮긴다.
 * 즉시 이동이라 `prefers-reduced-motion` 에서도 따로 할 일이 없다.
 *
 * 여기서 정한 viewport 는 이 창이 사는 동안의 화면 상태다. `.gil`·View·detail·Journey 로
 * 나가지 않는다.
 */
function revealSelection() {
  if (!current || (!current.seat.selectedStep && !current.seat.selectedCycle)) return;
  const anchor = layer.querySelector('[aria-selected="true"]');
  if (!anchor) return;
  const card = cardLayer.querySelector(".card");
  const frame = stage.getBoundingClientRect();
  const rect = (node) => {
    const box = node.getBoundingClientRect();
    return { l: box.left - frame.left, r: box.right - frame.left,
             t: box.top - frame.top, b: box.bottom - frame.top };
  };
  const a = rect(anchor);
  const both = card
    ? (() => { const c = rect(card);
               return { l: Math.min(a.l, c.l), r: Math.max(a.r, c.r),
                        t: Math.min(a.t, c.t), b: Math.max(a.b, c.b) }; })()
    : a;
  // 가장자리에 딱 붙지 않게 조금 물린다.
  const edge = 8;
  const room = viewport;
  room.scrollLeft = leastScroll(both.l - edge, both.r + edge, room.scrollLeft, room.clientWidth);
  room.scrollTop = leastScroll(both.t - edge, both.b + edge, room.scrollTop, room.clientHeight);
}

function renderGraph() {
  const stood = whereTheyStood();
  if (hasSelf(current.view)) map.dataset.axis = axis; else delete map.dataset.axis;
  current.plan = place(current.view, current.seat.collapsed, orientation);
  map.dataset.orientation = orientation;
  layer.innerHTML = "";
  fitStage(current.plan.width, current.plan.height);
  drawEdges();
  drawCycles();
  drawNodes();
  drawCard();
  giveBackTheirPlace(stood);
  revealSelection();
  drawMinimap();
}

// ── 확대와 미니맵 ────────────────────────────────────────────────────
//
// plan 의 좌표는 그대로 두고 stage 하나에 `scale()` 을 건다. 스크롤 자리는 zoom 상자가 (plan 크기 × 배율)
// 만큼 지니므로 Host 의 스크롤바가 실제 크기를 안다. 배율은 이 창이 사는 동안의 화면 상태다 —
// `.gil`·View·detail 로 나가지 않고, Project 를 바꿔도 그대로다(사람의 눈높이이지 Project 의 사실이 아니다).
let zoom = 1;
let stageSize = { width: 0, height: 0 };
function fitStage(width, height) {
  stageSize = { width, height };
  stage.style.width = `${width}px`;
  stage.style.minWidth = `${width}px`;
  stage.style.height = `${height}px`;
  applyZoom();
}
function applyZoom() {
  stage.style.transform = zoom === 1 ? "" : `scale(${zoom})`;
  zoomBox.style.width = `${Math.ceil(stageSize.width * zoom)}px`;
  zoomBox.style.height = `${Math.ceil(stageSize.height * zoom)}px`;
  zoomResetButton.textContent = `${Math.round(zoom * 100)}%`;
  zoomInButton.disabled = zoom >= 2.5;
  zoomOutButton.disabled = zoom <= 0.4;
  map.dataset.zoom = String(zoom);
}
/** 배율을 바꾸되 `pointer`(viewport 기준) 아래의 자리는 그대로 둔다. 없으면 가운데를 기준으로 삼는다. */
function setZoom(next, pointer = null) {
  const to = clampZoom(next);
  if (to === zoom) return;
  const from = zoom;
  const anchor = pointer || { x: viewport.clientWidth / 2, y: viewport.clientHeight / 2 };
  const scroll = zoomAround({ scrollLeft: viewport.scrollLeft, scrollTop: viewport.scrollTop }, anchor, from, to);
  zoom = to;
  applyZoom();
  viewport.scrollLeft = scroll.scrollLeft;
  viewport.scrollTop = scroll.scrollTop;
  drawMinimap();
}
zoomInButton.onclick = () => setZoom(stepZoom(zoom, +1));
zoomOutButton.onclick = () => setZoom(stepZoom(zoom, -1));
zoomResetButton.onclick = () => { setZoom(1); revealSelection(); };
// Ctrl/⌘ + 휠은 브라우저 확대 대신 Graph 확대다. 일반 휠은 그대로 스크롤이다.
viewport.addEventListener("wheel", (event) => {
  if (!(event.ctrlKey || event.metaKey)) return;
  event.preventDefault();
  const box = viewport.getBoundingClientRect();
  setZoom(stepZoom(zoom, event.deltaY < 0 ? +1 : -1), { x: event.clientX - box.left, y: event.clientY - box.top });
}, { passive: false });

/** 미니맵: 전체 Graph 를 작은 상자에, 지금 보이는 범위를 네모로. 끌면 그 자리로 굴러간다. */
let minimapFrameNow = null;
// SVG 요소에는 `hidden` property 가 없다 — attribute 로만 다룬다.
const hideMinimap = () => minimap.setAttribute("hidden", "");
function drawMinimap() {
  if (!current || !current.plan || !current.plan.nodes.length) { hideMinimap(); return; }
  const view = { scrollLeft: viewport.scrollLeft, scrollTop: viewport.scrollTop,
    clientWidth: viewport.clientWidth, clientHeight: viewport.clientHeight };
  if (!minimapNeeded(stageSize, zoom, view)) { hideMinimap(); return; }
  const frame = minimapFrame(stageSize);
  minimapFrameNow = frame;
  minimap.removeAttribute("hidden");
  minimap.setAttribute("width", frame.width);
  minimap.setAttribute("height", frame.height);
  minimap.setAttribute("viewBox", `0 0 ${frame.width} ${frame.height}`);
  minimap.innerHTML = "";
  for (const cycle of current.plan.cycles || []) {
    const bounds = cycleBounds(current.plan, cycle);
    if (!bounds) continue;
    minimap.appendChild(svg("rect", { class: "mini-cycle", x: bounds.x * frame.scale, y: bounds.y * frame.scale,
      width: Math.max(1, bounds.width * frame.scale), height: Math.max(1, bounds.height * frame.scale), rx: 2 }));
  }
  for (const node of current.plan.nodes) {
    const r = Math.max(1.5, radiusOf(node) * frame.scale);
    const attrs = { cx: node.x * frame.scale, cy: node.y * frame.scale, r };
    minimap.appendChild(node.kind === "cycle"
      ? svg("circle", { class: "mini-cycle-node", ...attrs })
      : svg("circle", { class: "mini-step", "data-kind": node.stepKind, "data-here": String(node.here), ...attrs }));
  }
  const seen = minimapViewport(frame, stageSize, zoom, view);
  minimap.appendChild(svg("rect", { class: "mini-view", x: seen.x, y: seen.y, width: seen.width, height: seen.height, rx: 1.5 }));
}
function minimapPointOf(event) {
  const box = minimap.getBoundingClientRect();
  return { x: Math.min(box.width, Math.max(0, event.clientX - box.left)),
    y: Math.min(box.height, Math.max(0, event.clientY - box.top)) };
}
function scrollToMinimap(event) {
  if (!minimapFrameNow) return;
  const view = { clientWidth: viewport.clientWidth, clientHeight: viewport.clientHeight };
  const target = scrollToMinimapPoint(minimapFrameNow, zoom, view, minimapPointOf(event));
  viewport.scrollLeft = target.scrollLeft;
  viewport.scrollTop = target.scrollTop;
}
let draggingMinimap = false;
minimap.addEventListener("pointerdown", (event) => {
  draggingMinimap = true;
  minimap.setPointerCapture?.(event.pointerId);
  scrollToMinimap(event);
  event.preventDefault();
});
minimap.addEventListener("pointermove", (event) => { if (draggingMinimap) scrollToMinimap(event); });
for (const end of ["pointerup", "pointercancel"]) minimap.addEventListener(end, () => { draggingMinimap = false; });
// 스크롤과 창 크기 변화는 보이는 범위의 네모만 옮긴다. Graph 를 다시 그리지 않는다.
viewport.addEventListener("scroll", () => { if (current) drawMinimap(); }, { passive: true });

function setOrientation(next) {
  if (!["vertical", "horizontal"].includes(next)) throw new Error("unknown DAG orientation");
  if (orientation === next) return;
  orientation = next;
  if (current) renderGraph(); // selected Step, detail, scope and folds are unchanged
}

/** 이 Cycle 이 **무엇을 묻고 있는가** — 종류마다 근거가 다르다.
 *
 *  Experiment 는 Define 에서, Interview 는 제 첫 Question 에서 읽는다. 예전에는 둘 다
 *  `experiment_definition` 하나로 판단해서, 닫힌 Question 이 있는 Interview 에도
 *  「아직 질문이 정의되지 않았다」가 떴다 — 화면이 **있는 것을 없다고** 말했다.
 *
 *  Report 를 여기서 뒤지지 않는다. 무엇을 물었는지는 read model 이 이미 정해 보낸다. */
function askedNow(here, view) {
  const define = here && here.experiment_definition;
  if (define) {
    return { title: define.problem, under: t('ui.success_criterion', { condition: define.success_condition }),
      criterion: define.success_condition };
  }
  const asked = here && here.interview_question;
  if (asked && asked.state === "asked") {
    return { title: asked.question, under: asked.response ? t('ui.response', { response: asked.response }) : null };
  }
  // 아직 질문이 기록되지 않았으면 제목은 열린 행동 계약의 목적, 그것도 없으면 Cycle 의 이름이다.
  // 상태 문장은 제목이 아니라 그 아래 한 줄이다(§1.1 — 짧은 제목과 실제 상태).
  const fallback = (view && view.current_will && view.current_will.objective) ||
    cycleName(view.current.cycle_ref, here ? here.kind : "");
  if (asked && asked.state === "asking") return { title: fallback, under: t('ui.asking') };
  if (asked && asked.state === "not_asked") return { title: fallback, under: t('ui.not_asked') };
  return { title: fallback, under: t('ui.undefined_question') };
}

/** 지금 하는 일의 **실제 상태** — View 가 말한 것만. 승인 대기는 Host 의 승인 패널이 따로 말한다.
 *  판정 값은 낱말로 옮기되 `failure` 를 반증으로 읽지 않는다(§1.2). */
function nowState(view) {
  if (view.chain?.state === "closed") {
    const verdict = word("ui.verdict", view.chain.report?.verdict);
    return { state: "done", text: verdict ? `${t('ui.state.done')} · ${verdict}` : t('ui.state.done') };
  }
  const here = cycleOf(view.current.cycle_ref);
  const step = here && here.steps.find((s) => s.step_ref === view.current.step_ref);
  if (step && step.state === "open") return { state: "in_progress", text: t('ui.in_progress') };
  return { state: "boundary", text: t('ui.state.boundary') };
}

/** 파일이 기준과 다르거나 보지 못했을 때만 한 줄. 정상(clean)이면 아무 말도 없다 — 원문 낱말은 「기록 상세」에 남는다.
 *  `verify_can_confirm` 은 「열린 Step 이 Verify 다」라는 사실이다(Monitor Model §3). 막힘을 지어내지 않는다. */
function worldWarning(world) {
  if (!world) return null;
  if (world.state === "dirty") {
    return world.verify_can_confirm === true ? t('ui.world_warning.dirty_verify') : t('ui.world_warning.dirty');
  }
  if (world.state === "unknown") {
    return t('ui.world_warning.unknown', { reason: world.reason ? ` — ${world.reason}` : "" });
  }
  return null;
}

function renderIntro() {
  const view = current.view;
  const here = cycleOf(view.current.cycle_ref);
  const asked = askedNow(here, view);
  intro.querySelector("h1").textContent = asked.title;
  intro.querySelector(".now-under").textContent = asked.under || "";
  const state = nowState(view);
  const chip = intro.querySelector(".now-state");
  chip.textContent = state.text;
  chip.dataset.state = state.state;
  const warning = intro.querySelector(".world-warning");
  const blocked = worldWarning(view.world);
  warning.textContent = blocked || "";
  warning.hidden = !blocked;
  intro.querySelector(".world").textContent = word(WORLD, view.world.state);
  // 식별자(chain·cycle·step)는 「기록 상세」의 한 줄이 지닌다. 바닥 줄은 읽기 전용이라는 사실만 말한다.
  status.textContent = t('ui.read_only');
  const summary = progressSummary(view);
  for (const field of ['position', 'action', 'done']) {
    intro.querySelector(`.progress-${field}`).textContent = summary[field];
  }
  // 완료 조건이 위의 성공 기준과 같은 문장이면 두 번 적지 않는다.
  intro.querySelector('.gil-progress dl').dataset.done =
    asked.criterion && summary.done === asked.criterion ? 'same' : 'own';
  intro.querySelector('.progress-records').textContent = `${summary.records} · ${summary.visuals}`;
  const observed = observeProgress(current.scopeId, view);
  const at = new Date(observed.observedAt).toLocaleTimeString();
  intro.querySelector('.progress-observed').textContent = observed.changed
    ? t('ui.observed_changed', { at })
    : t('ui.observed', { at });
  // 완전한 View 를 새로 읽었다 — 연결 문제의 글은 걷는다. 정상일 때 「조회 성공」을 따로 적지 않는다.
  intro.querySelector('.progress-connection').textContent = "";
  renderChain();
}

// ── Chain — 지금 어느 큰 작업 단위에 있는가 ──────────────────────────
//
// View 의 `current.chain_ref`·`chain`·`chains` 만 읽는다(Chain 저장 계약 「읽기와 UI」). 한 줄은
// 늘 보이고, 사이클 결과와 Chain 종료가 다를 때만 대비 한 줄이 더 선다. 목록은 펼쳐야 보인다.
// 이전 Chain 을 고르는 것은 **이 창의 표현 상태**다 — Current 도 `.gil` 도 바뀌지 않는다.
function renderChain() {
  const view = current.view;
  const line = chainLine(view);
  chainNow.textContent = line;
  chainNow.hidden = !line;
  const contrast = line ? chainContrast(view) : "";
  chainContrastLine.textContent = contrast;
  chainContrastLine.hidden = !contrast;
  const entries = chainListEntries(view);
  chainEntries.innerHTML = "";
  chainList.hidden = entries.length === 0;
  if (!entries.length) return;
  chainList.querySelector("summary").textContent = t('chain.list_summary', { n: entries.length });
  for (const one of entries) {
    const item = document.createElement("li");
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = one.label; // 글자다 — markup 으로 해석하지 않는다.
    button.dataset.chain = one.ref;
    button.dataset.current = String(one.isCurrent);
    button.setAttribute("aria-label", one.aria);
    button.setAttribute("aria-selected", String(current.seat.selectedChain === one.ref));
    button.onclick = () => selectChain(one.ref);
    item.appendChild(button);
    chainEntries.appendChild(item);
  }
}
/** 목록의 선택 표시만 맞춘다. 목록을 다시 세우지 않으므로 focus 가 떨어지지 않는다. */
function syncChainSelection() {
  if (!current) return;
  for (const button of chainEntries.querySelectorAll("button[data-chain]")) {
    button.setAttribute("aria-selected", String(current.seat.selectedChain === button.dataset.chain));
  }
}
function hideChain() {
  chainNow.hidden = true;
  chainContrastLine.hidden = true;
  chainList.hidden = true;
  chainEntries.innerHTML = "";
}

let disposeVisuals = () => {};
function renderDetail(node) {
  disposeVisuals(); disposeVisuals = () => {};
  detail.innerHTML = "";
  if (!node) {
    const empty = document.createElement("p");
    empty.className = "empty";
    empty.textContent = t('ui.select_hint');
    detail.appendChild(empty);
    return;
  }
  const head = document.createElement("small");
  const reportOwner = node.owner || {kind:'step',ref:node.step_ref};
  if (reportOwner.kind === 'chain') { renderChainDetail(node, head); return; }
  const isCycle = reportOwner.kind === 'cycle';
  head.textContent = isCycle
    ? t('ui.detail_cycle_head', { cycle: cycleName(node.cycle_ref,node.kind), state: node.state === 'open' ? t('ui.open') : t('ui.closed') })
    : `${cycleName(node.cycle_ref, (current && cycleOf(node.cycle_ref) || {}).kind)} · ${word(STEP_KIND, node.kind)} · ${node.state === "open" ? t('ui.open') : t('ui.closed')}`;
  const name = document.createElement("h2");
  name.textContent = reportOwner.ref;
  detail.append(head, name);
  if (current?.seat.detailStale) {
    const stale = document.createElement('p');
    stale.className = 'detail-stale';
    stale.textContent = t('ui.detail_stale');
    detail.prepend(stale);
  }
  if (isCycle) {
    const note = document.createElement('p');
    note.textContent = t('ui.cycle_report_note');
    detail.append(note);
  }
  // **시각 자료가 먼저다.** 사람은 그림으로 결과를 먼저 보고, 그 다음 글을 읽는다. Host 가
  // 시각 조회를 제공하면 Report 본문보다 위에 선다. 조회가 없으면(fixture Host) 본문만 남는다.
  const attachVisuals = () => {
    if (current && typeof window.GIL_HOST.mountVisuals === 'function') {
      disposeVisuals = window.GIL_HOST.mountVisuals(detail, current.scopeId, reportOwner);
    }
  };
  if (!node.report) {
    const empty = document.createElement("p");
    empty.className = "empty";
    empty.textContent = t('ui.no_report');
    detail.appendChild(empty);
    attachVisuals();
    return;
  }
  attachVisuals();
  if (!isCycle) renderSelfChange(node.step_ref);
  const list = document.createElement("dl");
  for (const field of node.report.fields) {
    const label = document.createElement("dt");
    label.textContent = field.name;
    const value = document.createElement("dd");
    value.textContent = field.value; // **글자다.** markup 으로 해석하지 않는다.
    list.append(label, value);
  }
  detail.appendChild(list);
}

/** The detail panel's self block for a Step: the items its close recorded or moved, as held now. */
function renderSelfChange(stepRef) {
  if (!current || !hasSelf(current.view)) return;
  const step = stepOf(stepRef);
  const items = changedItems(current.view, step);
  if (!items.length) return;
  const box = document.createElement("section");
  box.className = "self-change";
  const head = document.createElement("h3");
  head.textContent = `${t('self.detail_head')} — ${selfCardLines(step)[0]}`;
  const list = document.createElement("ul");
  for (const item of items) {
    const li = document.createElement("li");
    li.textContent = item.released
      ? t('self.item_released', { id: item.id })
      : `${item.id} · ${item.kind}${item.when ? ` (${t('self.when', { when: item.when })})` : ""} — ${item.text} [${item.source}]`;
    list.appendChild(li);
  }
  box.append(head, list);
  detail.appendChild(box);
}

/** One Step of the current View, by its reference. */
function stepOf(stepRef, cycleRef = cycleOfStep(stepRef)) {
  const one = cycleOf(cycleRef);
  return one ? one.steps.find((s) => s.step_ref === stepRef) || null : null;
}

/** The self panel: the pool as held now, the relations, and the strand newest first. */
function renderSelf() {
  const model = current ? poolModel(current.view) : null;
  selfAxis.hidden = !model;
  if (!model) { selfBody.innerHTML = ""; return; }
  axisSelect.value = axis;
  selfPool.hidden = axis === "world";
  selfPool.querySelector("summary").textContent = model.head;
  selfBody.innerHTML = "";
  const section = (title, entries, fill) => {
    if (!entries.length) return;
    const h = document.createElement("h3");
    h.textContent = title;
    const list = document.createElement("ul");
    for (const entry of entries) {
      const li = document.createElement("li");
      fill(li, entry);
      list.appendChild(li);
    }
    const box = document.createElement("div");
    box.append(h, list);
    selfBody.appendChild(box);
    return box;
  };
  const item = (tier) => (li, entry) => {
    li.dataset.tier = tier;
    li.dataset.source = entry.sourceKind;
    const name = document.createElement("b");
    name.textContent = `${entry.id} · ${entry.kind}`;
    const body = document.createElement("span");
    body.textContent = entry.when ? `${t('self.when', { when: entry.when })}: ${entry.text}` : entry.text;
    const meta = document.createElement("small");
    meta.className = "meta";
    meta.textContent = [entry.source, t('self.formed', { step: entry.formedAt }),
      entry.replaces ? t('self.replaces', { id: entry.replaces }) : null,
      entry.confirmedBy === "unconfirmed" ? t('self.unconfirmed') : entry.confirmedBy ? t('self.confirmed', { step: entry.confirmedBy }) : null,
    ].filter(Boolean).join(" · ");
    li.append(name, body, meta);
  };
  if (model.empty) {
    const none = document.createElement("p");
    none.className = "empty";
    none.textContent = t('self.empty');
    selfBody.appendChild(none);
  }
  section(t('self.long', { n: model.long.length }), model.long, item("long"));
  section(t('self.short', { n: model.short.length }), model.short, item("short"));
  section(t('self.relations', { n: model.relations.length }), model.relations, (li, r) => {
    li.textContent = `${r.id} · ${r.with} — ${r.description}`;
  });
  if (model.released) {
    const released = document.createElement("p");
    released.className = "released";
    released.textContent = t('self.released', { n: model.released });
    selfBody.appendChild(released);
  }
  const strand = section(t('self.strand', { n: model.strand.length }), model.strand, (li, one) => {
    li.textContent = `J${one.revision} · ${one.step} — ${one.line}`;
  });
  if (strand) strand.classList.add("strand");
}

/** Chain 상세 — 보고서 원문 칸, 이 Chain 이 가진 사이클 목록, 기록 식별자. 시각 자료 조회는 없다
 *  (Chain 자체의 typed visual 은 계약에 없다). 사이클을 누르면 기존 사이클 보고서 선택으로 간다. */
function renderChainDetail(node, head) {
  head.textContent = node.head;
  const name = document.createElement("h2");
  name.textContent = node.chain_ref;
  const note = document.createElement("p");
  note.textContent = node.note;
  detail.append(head, name, note);
  if (node.report) {
    const list = document.createElement("dl");
    for (const field of node.report.fields) {
      const label = document.createElement("dt");
      label.textContent = field.name;
      const value = document.createElement("dd");
      value.textContent = field.value; // **글자다.** markup 으로 해석하지 않는다.
      list.append(label, value);
    }
    detail.appendChild(list);
  } else {
    const empty = document.createElement("p");
    empty.className = "empty";
    empty.textContent = node.noReport;
    detail.appendChild(empty);
  }
  const cyclesHead = document.createElement("h3");
  cyclesHead.className = "chain-cycles-head";
  cyclesHead.textContent = node.cyclesHead;
  const cycles = document.createElement("ul");
  cycles.className = "chain-cycles";
  for (const one of node.cycles) {
    const item = document.createElement("li");
    if (one.known) {
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = one.label;
      button.dataset.cycle = one.ref;
      button.dataset.here = String(one.isHere);
      button.onclick = () => selectCycle(one.ref);
      item.appendChild(button);
    } else {
      // 목록에는 있으나 timeline 에 없다 — 다른 사이클로 물러서지 않고 그 사실만 적는다.
      const missing = document.createElement("span");
      missing.className = "chain-cycle-missing";
      missing.textContent = one.label;
      item.appendChild(missing);
    }
    cycles.appendChild(item);
  }
  const refs = document.createElement("p");
  refs.className = "chain-refs";
  refs.textContent = node.refs;
  detail.append(cyclesHead, cycles, refs);
}

// ── 사람이 누르는 것 ────────────────────────────────────────────────

/** 이전 Chain 보기 — 읽기 전용. View 에 없는 Chain 이면 선택을 비우고 아무것도 추측하지 않는다. */
function selectChain(chainRef) {
  if (!current) return;
  ++detailRequest; // Invalidate every in-flight Step detail request.
  const seat = current.seat;
  const node = chainDetail(current.view, chainRef);
  seat.selectedStep = null;
  seat.selectedCycle = null;
  seat.selectedChain = node ? node.chain_ref : null;
  seat.detail = node;
  seat.detailStale = false;
  if (noticeOwner === 'detail') clearNotice();
  syncChainSelection();
  renderGraph();
  renderDetail(seat.detail);
}

async function selectStep(stepRef) {
  if (!current) return;
  const owner = current;
  const { seat, scopeId } = owner;
  const request = ++detailRequest;
  seat.selectedCycle = null;
  seat.selectedChain = null;
  syncChainSelection();
  // 같은 scope 로 돌아와도 이전 화면의 요청은 끝난 것이다. 같은 Step 의 중복 조회도
  // 최신 요청만 화면에 닿는다 — 성공뿐 아니라 거절 글에도 같은 경계를 적용한다.
  const isCurrent = () => current === owner && seat.selectedStep === stepRef && request === detailRequest;
  if (seat.selectedStep !== stepRef && noticeOwner === "detail") clearNotice();
  seat.selectedStep = stepRef;
  // 같은 자리의 마지막 Report 만 보존한다. 다른 Step 을 고르면 옛 Report 를 즉시 걷는다.
  if (seat.detail?.step_ref !== stepRef) { seat.detail = null; seat.detailStale = false; }
  renderGraph();
  renderDetail(seat.detail);
  try {
    const node = await window.GIL_HOST.loadDetail(scopeId, stepRef);
    if (!isCurrent()) return;
    seat.detail = node;
    seat.detailStale = false;
    renderDetail(node);
    if (noticeOwner === "detail") clearNotice();
  } catch (error) {
    if (!isCurrent()) return;
    seat.detailStale = true;
    renderDetail(seat.detail);
    say(t('ui.detail_failed', { why: why(error) }) + (seat.detail ? t('ui.detail_last') : ""), "detail");
  }
}

/**
 * 승인을 기다리는 자리로 옮긴다 — 그 Cycle 의 마지막 Step 을 고르고 Graph 에서 보이게 한다.
 * 지금 자리(`current.step_ref`)가 그 Cycle 안이면 그 Step 이 마지막 노드다. 아니면 그 Cycle 에
 * 기록된 마지막 Step 이다. 그 Cycle 이 화면에 없거나 Step 이 없으면 아무것도 바꾸지 않는다.
 */
function selectWaitingStep(cycleRef) {
  if (!current) return false;
  const cycle = cycleOf(cycleRef);
  const here = current.view.current;
  const stepRef = here && here.cycle_ref === cycleRef && here.step_ref
    && cycle && cycle.steps.some((s) => s.step_ref === here.step_ref)
    ? here.step_ref
    : cycle && cycle.steps.length ? cycle.steps[cycle.steps.length - 1].step_ref : null;
  if (!stepRef) return false;
  if (current.seat.collapsed.has(cycleRef)) current.seat.collapsed.delete(cycleRef);
  void selectStep(stepRef);
  revealSelection();
  return true;
}

function selectCycle(cycleRef) {
  if (!current) return;
  ++detailRequest; // Invalidate every in-flight Step detail request.
  const cycle = cycleOf(cycleRef);
  const seat = current.seat;
  seat.selectedStep = null;
  seat.selectedChain = null;
  seat.selectedCycle = cycle ? cycleRef : null;
  seat.detail = cycle ? cycleReportDetail(cycle) : null;
  syncChainSelection();
  seat.detailStale = false;
  if (noticeOwner === 'detail') clearNotice();
  renderGraph();
  renderDetail(seat.detail);
}

function collapseCycle(cycleRef) {
  current.seat.collapsed.add(cycleRef);
  renderGraph();
}

function expandCycle(cycleRef) {
  current.seat.collapsed.delete(cycleRef);
  renderGraph();
  // 접혀 있는 동안 원으로 투영됐던 선택이 제 Step 으로 돌아온다.
  if (current.seat.selectedStep) renderDetail(current.seat.detail);
}

// ── Project scope 전환 ──────────────────────────────────────────────

/**
 * 마지막으로 검증된 View 가 **최신이 아닐 수 있다**는 사실을 따로 세운다(§9.1.1-6).
 *
 * 화면의 Graph 를 지우지 않는다. 실패를 `dirty` 나 빈 Graph 로 바꾸지도 않는다 — 그것은
 * 일어난 일이 아니다. 마지막으로 확인된 사실은 그대로 두고, **확인하지 못했다는 사실**만
 * 옆에 적는다.
 */
function markStale(error) {
  stale.replaceChildren(document.createTextNode(t('ui.stale')));
  const more = document.createElement("details");
  const head = document.createElement("summary");
  head.textContent = t('ui.stale_why');
  const said = document.createElement("p");
  said.textContent = why(error); // Host 가 준 말 그대로 — 줄이지 않는다.
  more.append(head, said);
  stale.appendChild(more);
  stale.dataset.shown = "true";
}
function markFresh() {
  stale.replaceChildren();
  stale.dataset.shown = "false";
}

/**
 * 조회가 도는 중인가, 그리고 **끝나면 한 번 더 봐야 하는가.**
 *
 * 자동 갱신과 손으로 누른 새로고침이 같은 자리를 쓴다. 둘이 따로 놀면 백 개의 event 가
 * 백 개의 완전한 조회를 만든다.
 *
 * 도는 중에 온 것은 **한 비트**로만 남긴다 — 지금 조회를 취소하지도, 결과를 합치지도
 * 않는다. 끝난 뒤 딱 한 번 더 본다(§5).
 */
let reading = null;
let readAgain = false;

/** 사람이 누르는 새로고침 — **완전한 View** 를 다시 읽는다. 부분 갱신은 없다(§8). */
async function refresh() {
  if (!current) return;
  // 이미 돌고 있으면 그 한 비트만 남기고 그 조회에 얹힌다.
  if (reading) {
    readAgain = true;
    return reading;
  }
  reading = readOnce().finally(() => {
    reading = null;
  });
  const first = reading;
  await first;
  // 도는 동안 무언가 왔다면 **정확히 한 번** 더 본다.
  if (readAgain) {
    readAgain = false;
    await refresh();
  }
  return first;
}

/** 완전한 View 하나를 읽어 화면을 통째로 간다. */
async function readOnce() {
  if (!current) return;
  const scopeId = current.scopeId;
  busyOn("refreshing", refreshButton);
  try {
    const view = await window.GIL_HOST.loadView(scopeId);
    if (!current || current.scopeId !== scopeId) return; // 그새 Project 가 바뀌었다
    if (view.schema_version !== SUPPORTED_SCHEMA) {
      markStale({ code: "unsupported_vocabulary",
                  said: t('ui.schema_unreadable', { version: view.schema_version }) });
      return;
    }
    // **통째로 갈아 끼운다.** 옛 View 에 새 조각을 얹어 사실을 만들지 않는다.
    current.view = view;
    markFresh();
    renderIntro();
    renderSelf();
    renderGraph();

    // 고른 Chain 의 상세는 **새 View 에서** 다시 만든다. 새 View 에 없으면 선택과 상세를 비운다.
    if (current.seat.selectedChain) {
      selectChain(current.seat.selectedChain);
      return;
    }
    if (current.seat.selectedCycle) {
      selectCycle(current.seat.selectedCycle);
      return;
    }
    // 고른 Step 이 새 View 에도 있으면 그 자리의 상세를 다시 읽는다. 없어졌으면 **다른
    // Step 을 추측하지 않고** 선택과 상세를 비운다(§7). 접힘은 그대로 둔다 — 그것은
    // 이 창의 표현 상태이지 Project 의 사실이 아니다.
    const chosen = current.seat.selectedStep;
    if (chosen) {
      const still = view.timeline.some((one) => one.steps.some((s) => s.step_ref === chosen));
      if (still) {
        await selectStep(chosen);
      } else {
        current.seat.selectedStep = null;
        current.seat.detail = null;
        if (noticeOwner === "detail") clearNotice();
        renderGraph();
        renderDetail(null);
      }
    }
  } catch (error) {
    // 마지막으로 검증된 View 는 그대로 둔다.
    markStale(error);
  } finally {
    busyOff(refreshButton);
  }
}

/** 사람이 폴더를 고른다. **취소는 아무 일도 아니다**(§9.1.1-8). */
async function openProject() {
  busyOn("picking", openButton);
  try {
    // 사람이 고르개를 만지는 동안 — 창은 계속 움직인다.
    const picked = await window.GIL_HOST.addProject();
    // **취소는 아무 일도 아니다.** 진행 줄만 걷고 나간다(§9.1.1-8).
    if (!picked) return;
    clearNotice();
    busyOn("opening", openButton);
    await listScopes();
    scopeSelect.value = picked.scope_id;
    await showScope(picked.scope_id);
  } catch (error) {
    say(why(error));
  } finally {
    busyOff(openButton);
  }
}

/**
 * 아무 Project 도 고르지 않은 상태로 화면을 비운다.
 *
 * 「고르지 않는다」는 **화면에도 아무것도 없다**는 뜻이어야 한다. 앞서 보던 Graph 가 남아
 * 있으면 사람은 그것이 지금 고른 것이라고 읽는다.
 */
function chooseNothing() {
  current = null;
  if (noticeOwner === "detail") clearNotice();
  layer.innerHTML = "";
  wires.innerHTML = "";
  cardLayer.innerHTML = "";
  hideChain();
  selfAxis.hidden = true;
  renderDetail(null);
  markFresh();
}

/**
 * 지금 Project 를 목록에서 뺀다 — **이 창의 설정에서만.**
 *
 * Project 폴더 · `.gil` · Artifact · Snapshot · Report 는 하나도 건드리지 않는다. 그래서
 * 「지운다」가 아니라 「뺀다」라고 적는다 — 사람이 파일이 사라진다고 오해하면 안 된다.
 *
 * 뺀 것이 보고 있던 것이면 **빈 선택**으로 간다. 다른 Project 를 추측해 열지 않는다(§9.1.2).
 */
async function forgetProject() {
  if (!current) return;
  const scopeId = current.scopeId;
  forgetButton.disabled = true;
  try {
    await window.GIL_HOST.forgetProject(scopeId);
    chooseNothing();
    seats.delete(scopeId);
    await listScopes();
  } catch (error) {
    say(why(error));
  } finally {
    forgetButton.disabled = false;
  }
}

async function showScope(scopeId) {
  clearNotice();
  // **이전 Project 의 화면을 먼저 비운다.** 새 사실이 오기 전에 옛 사실이 남아 있으면
  // 그 짧은 순간에 두 Project 가 한 화면에 섞인다.
  current = null;
  layer.innerHTML = "";
  wires.innerHTML = "";
  cardLayer.innerHTML = "";
  viewport.scrollLeft = 0;
  viewport.scrollTop = 0;
  hideMinimap();
  hideChain();
  renderDetail(null);

  markFresh();
  busyOn("opening", null);
  let view;
  try {
    view = await window.GIL_HOST.loadView(scopeId);
  } catch (error) {
    say(t('ui.project_failed', { why: why(error) }));
    return;
  } finally {
    busyOff(null);
  }
  if (view.schema_version !== SUPPORTED_SCHEMA) {
    say(t('ui.schema_unsupported', { version: view.schema_version, supported: SUPPORTED_SCHEMA }));
    return;
  }
  current = { scopeId, view, seat: seatOf(scopeId), plan: null };
  introSection.hidden = false;
  mapSection.hidden = false;
  detail.hidden = false;
  emptyState.hidden = true;
  renderIntro();
  renderSelf();
  renderGraph();
  if (current.seat.selectedChain) selectChain(current.seat.selectedChain);
  else if (current.seat.selectedCycle) selectCycle(current.seat.selectedCycle);
  else renderDetail(current.seat.detail);
}

/**
 * 이름이 같은 것이 둘 이상이면 **보이기 위해서만** 짧은 꼬리를 붙인다(§9.1.2).
 *
 * 꼬리는 주소가 아니다. Host 로 가는 요청은 언제나 **전체 scope** 를 쓴다 — 고르개의
 * `value` 가 그것이고, 이 함수는 `textContent` 에만 손댄다.
 */
function tellApart(scopes) {
  const seen = new Map();
  for (const one of scopes) seen.set(one.label, (seen.get(one.label) || 0) + 1);
  return (one) => {
    if ((seen.get(one.label) || 0) < 2) return one.label;
    const tail = String(one.scope_id).split(":").pop().slice(0, 6);
    return `${one.label} (${tail})`;
  };
}

/** 고르개를 Host 가 말한 목록으로 다시 세운다. 개수를 세지도 이름을 짓지도 않는다. */
async function listScopes() {
  const scopes = await window.GIL_HOST.listProjects();
  const naming = tellApart(scopes);
  scopeSelect.innerHTML = "";
  for (const one of scopes) {
    const option = document.createElement("option");
    option.value = one.scope_id;   // **언제나 전체 scope.**
    // 크기는 **등록부가 지닌 값**을 그대로 읽는다. 이름 안에 숫자를 적어 두면 Project 가
    // 자랄 때 이름만 낡는다. 없는 Host 도 있다 — 그러면 이름만 적는다.
    const size = Number.isInteger(one.cycles) && Number.isInteger(one.steps)
      ? ` · Cycle ${one.cycles} · Step ${one.steps}`
      : "";
    // 못 여는 것도 목록에 남는다 — 사람이 등록해 둔 사실은 사라지지 않는다(§9.1.2).
    const gone = one.unavailable ? ` — ${refusalText(one.unavailable) || one.unavailable}` : "";
    if (one.unavailable) option.dataset.unavailable = one.unavailable;
    option.textContent = `${naming(one)}${size}${gone}`;
    scopeSelect.appendChild(option);
  }
  // **연 Project 가 없으면 그 사실을 곧바로 보인다.** 「불러오는 중…」이 남아 있으면
  // 사람은 무언가 오고 있다고 믿고 기다린다 — 오지 않는데.
  const none = scopes.length === 0;
  emptyState.hidden = !none;
  scopeSelect.hidden = none;
  refreshButton.disabled = none;
  introSection.hidden = none;
  mapSection.hidden = none;
  if (none) selfAxis.hidden = true;
  detail.hidden = none;
  forgetButton.hidden = none || typeof window.GIL_HOST.forgetProject !== "function";
  return scopes;
}

async function checkForUpdate() {
  busyOn("updating", updateButton);
  try {
    const found = await window.GIL_HOST.checkUpdate();
    if (!found) {
      say(t('ui.up_to_date'));
      return;
    }
    const notes = found.body ? `\n\n${found.body}` : "";
    const approved = window.confirm(t('ui.update_confirm', { version: found.version, current: found.current_version, notes }));
    if (!approved) return;
    working.textContent = t('ui.downloading');
    await window.GIL_HOST.installUpdate(found.version);
    say(t('ui.update_started'));
  } catch (error) {
    say(t('ui.update_failed', { why: why(error) }));
  } finally {
    busyOff(updateButton);
  }
}

// ── Host 연결 — Codex 와 Claude Desktop, 같은 손잡이 하나씩 ──────────────────
//
// 두 Host 는 **같은 고정 런처**를 등록한다. 다른 것은 등록을 적는 자리(공식 CLI / Desktop 설정
// 파일)와 사람에게 보이는 이름뿐이다. 이 bundle 은 그 차이를 모른다 — Host 가 준 문의 이름과
// 사람의 말만 다르다. 사용자가 고른 Host 하나만 바꾸고, 다른 Host 의 등록은 읽지도 않는다.
// The sentences live in the language tables under ui.host.<key>.*; only the door names stay here.
const HOSTS = {
  codex: {
    label: "Codex",
    capability: "codexCapability", connection: "codexConnection",
    connect: "connectCodex", disconnect: "disconnectCodex", repair: "repairCodexConnection",
  },
  claude: {
    label: "Claude Desktop",
    capability: "claudeCapability", connection: "claudeConnection",
    connect: "connectClaude", disconnect: "disconnectClaude", repair: "repairClaudeConnection",
  },
};
const hostSay = (key, what, args) => t(`ui.host.${key}.${what}`, args);
const hostState = { codex: "unknown", claude: "unknown" };
const hostButton = (key) => connectHostButtons.find((one) => one.dataset.host === key);
const hostApi = (key, name) => window.GIL_HOST[HOSTS[key][name]];

async function connectHost(key) {
  const host = HOSTS[key], button = hostButton(key);
  busyOn("connecting", button);
  try {
    if (!window.confirm(hostSay(key, "connect_ask"))) return;
    say(await hostApi(key, "connect")());
    await refreshHostConnection(key);
  } catch (error) {
    say(t('ui.host.connect_failed', { host: host.label, why: why(error) }));
  } finally {
    busyOff(button);
    button.disabled = hostState[key] === "conflict";
  }
}

async function disconnectHost(key) {
  const host = HOSTS[key], button = hostButton(key);
  busyOn("disconnecting", button);
  try {
    if (!window.confirm(hostSay(key, "disconnect_ask"))) return;
    say(await hostApi(key, "disconnect")());
    await refreshHostConnection(key);
  } catch (error) {
    say(t('ui.host.disconnect_failed', { host: host.label, why: why(error) }));
  } finally {
    busyOff(button);
    button.disabled = hostState[key] === "conflict";
  }
}

async function repairHostConnection(key) {
  const host = HOSTS[key], button = hostButton(key);
  busyOn("connecting", button);
  try {
    if (!window.confirm(hostSay(key, "repair_ask"))) return;
    say(await hostApi(key, "repair")());
    await refreshHostConnection(key);
  } catch (error) {
    say(t('ui.host.repair_failed', { host: host.label, why: why(error) }));
  } finally {
    busyOff(button);
  }
}

/** 연결 상태는 **그 Host 하나**를 다시 읽어 정한다. 다른 Host 의 상태를 섞지 않는다. */
async function refreshHostConnection(key) {
  const host = HOSTS[key], button = hostButton(key);
  const connection = await hostApi(key, "connection")();
  hostState[key] = connection.state;
  button.hidden = false;
  button.disabled = false;
  // 등록이 가리키는 실행 파일을 그대로 보여 준다 — 사람이 옛 버전 폴더의 Core 와 고정 런처를 구분할 수 있게.
  const registered = connection.command ? t('ui.host.registered', { command: connection.command }) : "";
  const running = connection.desktop_running === true ? t('ui.host.running', { host: host.label }) : "";
  if (hostState[key] === "connected") {
    button.textContent = t('ui.host.disconnect', { host: host.label });
    button.title = t('ui.host.disconnect_title', { registered, running });
    button.onclick = () => disconnectHost(key);
  } else if (hostState[key] === "not_connected") {
    button.textContent = t('ui.host.connect', { host: host.label });
    button.title = `${hostSay(key, "connect_title")}${running}`;
    button.onclick = () => connectHost(key);
  } else if (hostState[key] === "conflict") {
    // 사용자가 직접 만든 동명 등록. 읽기만 하고 바꾸지 않는다.
    button.textContent = t('ui.host.conflict', { host: host.label });
    button.title = t('ui.host.conflict_title', { registered });
    button.disabled = true;
    button.onclick = null;
  } else {
    button.textContent = t('ui.host.repair', { host: host.label });
    button.title = `${hostSay(key, "repair_title")}${registered}${running}`;
    button.onclick = () => repairHostConnection(key);
  }
}

function showHostUnavailable(key, message) {
  const host = HOSTS[key], button = hostButton(key);
  hostState[key] = "unavailable";
  button.hidden = false;
  button.disabled = false;
  button.textContent = t('ui.host.retry', { host: host.label });
  button.title = message;
  button.onclick = async () => {
    busyOn("connecting", button);
    try {
      await refreshHostConnection(key);
      say(t('ui.host.rechecked', { host: host.label }));
    } catch (error) {
      showHostUnavailable(key, why(error));
      say(t('ui.host.check_failed', { host: host.label, why: why(error) }));
    } finally {
      busyOff(button);
    }
  };
}

/** 시작할 때 Host 하나의 손잡이를 세운다. 문이 그 Host 를 모르면 손잡이는 숨은 채로 남는다. */
async function startHostConnection(key) {
  const host = HOSTS[key], button = hostButton(key);
  if (!button || typeof window.GIL_HOST[host.capability] !== "function" ||
      typeof window.GIL_HOST[host.connection] !== "function") return;
  try {
    const capability = await hostApi(key, "capability")();
    if (capability.runtime_version) {
      runtimeStatus.textContent = `Core ${capability.runtime_version}`;
    }
    if (!capability.supported) {
      button.hidden = true;
    } else if (!capability.runtime_installed) {
      hostState[key] = "unavailable";
      button.hidden = false;
      button.disabled = true;
      button.textContent = t('ui.host.install_check');
      button.title = t('ui.host.runtime_missing');
    } else if (capability.cli_found === false) {
      showHostUnavailable(key, hostSay(key, "tool_missing"));
      say(hostSay(key, "tool_missing"));
    } else {
      await refreshHostConnection(key);
    }
  } catch (error) {
    showHostUnavailable(key, why(error));
    say(t('ui.host.check_failed', { host: host.label, why: why(error) }));
  }
}

async function start() {
  if (!window.GIL_HOST) {
    say(t('ui.no_host'));
    return;
  }
  // **문이 할 수 있는 것만 켠다.** bundle 은 어느 Host 인지 모르지만, 그 문에 폴더를 고르는
  // 손잡이가 달려 있는지는 볼 수 있다. fixture Host 에는 없다.
  const canPick = typeof window.GIL_HOST.addProject === "function";
  openButton.hidden = !canPick;
  openButton.onclick = openProject;
  refreshButton.onclick = refresh;
  scopeSelect.onchange = () => showScope(scopeSelect.value);

  forgetButton.onclick = forgetProject;

  for (const key of Object.keys(HOSTS)) await startHostConnection(key);

  if (typeof window.GIL_HOST.updateCapability === "function") {
    try {
      const capability = await window.GIL_HOST.updateCapability();
      updateButton.hidden = !capability.configured;
      updateButton.onclick = checkForUpdate;
    } catch (error) {
      updateButton.hidden = true;
    }
  }

  // 창 밖에서 오는 말 — 있는 Host 에서만. **사실은 이 길로 오지 않는다.**
  if (typeof window.GIL_HOST.listen === "function") {
    // menu bar 의 새로고침은 **hint 한 줄**이다. 받는 쪽이 제 경계로 완전한 View 를
    // 다시 조회한다 — 부분 갱신을 합쳐 사실을 만들지 않는다(§8).
    window.GIL_HOST.listen("gil://refresh", () => {
      return refresh();
    });
    window.GIL_HOST.listen("gil://connection", (error) => {
      if (!current) return;
      intro.querySelector('.progress-connection').textContent = error ? t('ui.connection_lost') : t('ui.connection_restored');
    });
    // 이 창의 사정. Graph 를 건드리지 않고 한 줄로 알린다.
    window.GIL_HOST.listen("gil://say", (said) => {
      if (!said) return;
      // 자동 갱신이 (다시) 섰다 — 앞서 적어 둔 그 말만 걷는다. 남의 알림은 건드리지
      // 않는다. 성공했다고 따로 알리지도 않는다(토스트를 쌓지 않는다).
      if (said.code === "watch_live") {
        if (noticeOwner === "say:watch_unavailable") clearNotice();
        return;
      }
      if (said.said) say(said.said, said.code ? `say:${said.code}` : null);
    });
  }

  const scopes = await listScopes();
  if (!scopes.length) {
    chooseNothing();
    return;
  }

  // **마지막으로 보던 것 하나만 연다**(§9.1.2). 등록됐다는 이유로 나머지를 읽지 않는다.
  //
  // 그 Host 가 무엇을 마지막으로 보았는지 모르면(fixture Host 가 그렇다) 목록의 첫 칸을
  // 연다 — 그 Host 에는 「마지막」이라는 것이 없기 때문이다.
  let start = scopes[0];
  if (typeof window.GIL_HOST.opening === "function") {
    let opened = null;
    try {
      opened = await window.GIL_HOST.opening();
    } catch (error) {
      say(why(error));
    }
    if (opened && opened.settings_refusal) {
      // 설정을 읽지 못했다. **원본은 그대로**이고 이번 실행만 임시로 돈다.
      settingsSay.textContent = opened.settings_refusal.said;
      settingsSay.dataset.shown = "true";
    }
    const last = opened && opened.last_selected;
    // 마지막 선택이 없거나 목록에 없으면 **아무것도 고르지 않는다.**
    start = last ? scopes.find((one) => one.scope_id === last) : null;
  }
  if (!start) {
    chooseNothing();
    return;
  }
  if (start.unavailable) {
    chooseNothing();
    // 열 수 없다는 사실만 말하고 **다른 Project 로 물러서지 않는다.**
    scopeSelect.value = start.scope_id;
    say(t('ui.last_unavailable', { why: refusalText(start.unavailable) || start.unavailable }));
    return;
  }
  scopeSelect.value = start.scope_id;
  await showScope(start.scope_id);
}

window.addEventListener("resize", () => {
  if (!current) return;
  drawCard();
  revealSelection();
  drawMinimap();
});

// 시험이 들여다보는 자리 — 화면이 말하는 것을 프로그램으로도 물을 수 있게.
window.GIL_COMPANION = {
  clearVisuals: () => disposeVisuals(),
  scopeId: () => current && current.scopeId,
  plan: () => current && current.plan,
  setOrientation,
  axis: () => axis,
  setAxis: (next) => { axisSelect.value = axisOf(next); axisSelect.dispatchEvent(new Event("change")); },
  zoom: () => zoom,
  setZoom,
  seats,
  showScope,
  selectStep,
  selectCycle,
  selectChain,
  selectWaitingStep,
  collapseCycle,
  expandCycle,
  revealSelection,
  refresh,
  openProject,
  working: () => working.textContent,
  listScopes,
  forgetProject,
  checkForUpdate,
  start,
  ready: start(),
};
