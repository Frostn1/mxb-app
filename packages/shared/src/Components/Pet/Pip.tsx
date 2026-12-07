/**
 * Pip, the MXB pet: a mud chick with its goggles pushed up. The same character FrostMod draws
 * running Coach's line in game (`coachpet.h` there, as pixel art); this is the app's drawing of it.
 *
 * Pure SVG in a 100 x 100 box, so it scales to any size and follows no theme. Its look (feather
 * colour, something on its head) is the player's pick in Settings > Appearance > Pip.
 */

export type PipFace = "idle" | "blink" | "happy" | "wow" | "scared" | "sleep";

/** Feather colours, in the order FrostMod numbers them (`petcolor=` there). Yellow is stock. */
export const PIP_COLORS = ["yellow", "white", "brown", "grey", "orange", "blue", "pink", "green"] as const;
export type PipColor = (typeof PIP_COLORS)[number];

/** Something on its head, in FrostMod's order (`pethat=`). */
export const PIP_HATS = ["none", "cap", "helmet", "crown", "sunglasses"] as const;
export type PipHat = (typeof PIP_HATS)[number];

/** Body, belly, wing shade: the same values FrostMod draws in game (petride.h FeathersOf). */
export const PIP_FEATHERS: Record<PipColor, { body: string; belly: string; dark: string }> = {
  yellow: { body: "#ffc93c", belly: "#ffe48a", dark: "#f2b21f" },
  white: { body: "#f4f1ea", belly: "#ffffff", dark: "#d6cfc2" },
  brown: { body: "#a8693a", belly: "#d9a77a", dark: "#8a5129" },
  grey: { body: "#8c8f99", belly: "#c4c7cf", dark: "#6d707a" },
  orange: { body: "#ff8a3d", belly: "#ffc08a", dark: "#e8691a" },
  blue: { body: "#5aa9ff", belly: "#a8d4ff", dark: "#3a86e0" },
  pink: { body: "#ff8fb8", belly: "#ffc6dc", dark: "#e86c9a" },
  green: { body: "#6cc96a", belly: "#b4e6a8", dark: "#4ea84c" },
};

const EYE = "#1b1b1b";

function Face({ face }: { face: PipFace }) {
  const y = 52, dx = 12, cx = 50, my = y + 13;
  const smile = <path d={`M${cx - 4} ${my} q4 3.5 8 0`} stroke={EYE} strokeWidth={2} fill="none" strokeLinecap="round" />;
  switch (face) {
    case "blink":
      return (
        <>
          <path d={`M${cx - dx - 4} ${y} h8 M${cx + dx - 4} ${y} h8`} stroke={EYE} strokeWidth={2.4} strokeLinecap="round" />
          {smile}
        </>
      );
    case "happy":
      return (
        <>
          <ellipse cx={cx - dx - 5} cy={y + 8} rx={4} ry={2.4} fill="#ff7a8a" opacity={0.55} />
          <ellipse cx={cx + dx + 5} cy={y + 8} rx={4} ry={2.4} fill="#ff7a8a" opacity={0.55} />
          <path
            d={`M${cx - dx - 4.5} ${y + 1.5} q4.5 -6 9 0 M${cx + dx - 4.5} ${y + 1.5} q4.5 -6 9 0`}
            stroke={EYE}
            strokeWidth={2.6}
            fill="none"
            strokeLinecap="round"
          />
          <path d={`M${cx - 7} ${my - 2} q7 10 14 0 z`} fill="#7a2230" />
          <path d={`M${cx - 3.5} ${my + 2.4} q3.5 2 7 0`} fill="#ff8a9a" />
        </>
      );
    case "wow":
      return (
        <>
          <path d="M18 22 l3 6 l6 -3 l-6 -3 z M80 20 l3 5 l5 -3 l-5 -2 z" fill="#ffd23f" />
          {[-dx, dx].map((o) => (
            <g key={o}>
              <circle cx={cx + o} cy={y} r={6} fill={EYE} />
              <circle cx={cx + o + 2} cy={y - 2} r={2.2} fill="#fff" />
              <circle cx={cx + o - 2} cy={y + 2.4} r={1} fill="#fff" />
            </g>
          ))}
          <ellipse cx={cx} cy={my + 1} rx={4} ry={5} fill="#7a2230" />
        </>
      );
    case "scared":
      return (
        <>
          <path d="M80 30 q4 7 0 10 q-4 -3 0 -10 z" fill="#7fd0ff" />
          {[-dx, dx].map((o) => (
            <g key={o}>
              <circle cx={cx + o} cy={y} r={6} fill="#fff" stroke={EYE} strokeWidth={1.6} />
              <circle cx={cx + o} cy={y} r={1.8} fill={EYE} />
            </g>
          ))}
          <path
            d={`M${cx - 7} ${my + 1} l3.5 -2.5 l3.5 2.5 l3.5 -2.5 l3.5 2.5`}
            stroke={EYE}
            strokeWidth={2}
            fill="none"
            strokeLinejoin="round"
          />
        </>
      );
    case "sleep":
      return (
        <>
          <path
            d={`M${cx - dx - 4.5} ${y} q4.5 4 9 0 M${cx + dx - 4.5} ${y} q4.5 4 9 0`}
            stroke={EYE}
            strokeWidth={2.4}
            fill="none"
            strokeLinecap="round"
          />
          <ellipse cx={cx} cy={my + 1} rx={2} ry={2.4} fill={EYE} opacity={0.7} />
        </>
      );
    default:
      return (
        <>
          {[-dx, dx].map((o) => (
            <g key={o}>
              <ellipse cx={cx + o} cy={y} rx={3.6} ry={4.6} fill={EYE} />
              <circle cx={cx + o + 1.2} cy={y - 1.6} r={1.2} fill="#fff" />
            </g>
          ))}
          {smile}
        </>
      );
  }
}

function Goggles() {
  return (
    <>
      <rect x={22} y={31} width={56} height={9} rx={4.5} fill="#2b2b2b" />
      <ellipse cx={38} cy={35} rx={9} ry={7} fill="#ff7a1a" stroke="#2b2b2b" strokeWidth={2.5} />
      <ellipse cx={62} cy={35} rx={9} ry={7} fill="#ff7a1a" stroke="#2b2b2b" strokeWidth={2.5} />
      <path d="M34 33 l5 -2 M58 33 l5 -2" stroke="#fff" strokeWidth={2} opacity={0.7} strokeLinecap="round" />
    </>
  );
}

export default function Pip({
  face = "idle",
  color = "yellow",
  hat = "none",
  className,
}: {
  face?: PipFace;
  color?: PipColor;
  hat?: PipHat;
  className?: string;
}) {
  const f = PIP_FEATHERS[color] ?? PIP_FEATHERS.yellow;
  const onTop = hat === "cap" || hat === "helmet" || hat === "crown";
  return (
    <svg viewBox="0 0 100 100" className={className} overflow="visible" aria-hidden="true">
      <ellipse cx={50} cy={94} rx={24} ry={4} fill="#000" opacity={0.2} />
      <path d="M40 84 l0 9 h6 M58 84 l0 9 h6" stroke="#e8761a" strokeWidth={4} strokeLinecap="round" fill="none" />
      <ellipse cx={50} cy={58} rx={33} ry={30} fill={f.body} />
      <ellipse cx={50} cy={66} rx={22} ry={17} fill={f.belly} />
      <path d="M21 66 q-9 -2 -10 -10 q8 0 12 4" fill={f.dark} />
      <path d="M79 66 q9 -2 10 -10 q-8 0 -12 4" fill={f.dark} />
      {!onTop && <path d="M44 22 q4 -12 8 0 q4 -10 7 1" stroke={f.dark} strokeWidth={4} fill="none" strokeLinecap="round" />}
      {hat === "helmet" && (
        <>
          <path d="M18 46 Q16 8 50 8 Q84 8 82 46 Z" fill="#f4f4f4" stroke="#d0d0d0" strokeWidth={1.5} />
          <path d="M44 9 h12 v36 h-12 z" fill="#2f6fe0" />
          <path d="M26 20 Q50 4 74 20 l4 -6 Q50 -6 22 14 z" fill="#2f6fe0" />
        </>
      )}
      {hat !== "sunglasses" && <Goggles />}
      {hat === "cap" && (
        <>
          <path d="M26 30 Q26 6 50 6 Q74 6 74 30 Z" fill="#e53935" />
          <ellipse cx={50} cy={30} rx={30} ry={5} fill="#a82020" />
          <circle cx={50} cy={7} r={3} fill="#a82020" />
        </>
      )}
      {hat === "crown" && (
        <>
          <path d="M32 29 L31 11 L41 20 L50 6 L59 20 L69 11 L68 29 Z" fill="#ffd23f" stroke="#c99a00" strokeWidth={2} strokeLinejoin="round" />
          <rect x={31} y={25} width={38} height={5} rx={1.5} fill="#c99a00" />
          <circle cx={41} cy={21} r={2.4} fill="#e53935" />
          <circle cx={59} cy={21} r={2.4} fill="#e53935" />
          <circle cx={50} cy={17} r={2.6} fill="#2f6fe0" />
        </>
      )}
      <path d="M30 76 q4 3 8 1 M64 79 q4 1 7 -2" stroke="#8a5a2b" strokeWidth={3} opacity={0.55} fill="none" strokeLinecap="round" />
      <Face face={face} />
      {hat === "sunglasses" && (
        <>
          <path d="M28 46 h44" stroke="#141414" strokeWidth={3} />
          <rect x={29} y={45} width={18} height={13} rx={5} fill="#141414" />
          <rect x={53} y={45} width={18} height={13} rx={5} fill="#141414" />
          <path d="M33 49 l6 -2 M57 49 l6 -2" stroke="#6a7a90" strokeWidth={2.2} strokeLinecap="round" />
        </>
      )}
    </svg>
  );
}
