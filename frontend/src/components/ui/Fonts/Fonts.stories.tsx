import type { Meta, StoryObj } from "@storybook/react-vite";
import { expect } from "storybook/test";

import dmSansUrl from "@/assets/font/DM_Sans/DMSans[opsz,wght].woff2?url";
import spaceGroteskUrl from "@/assets/font/Space_Grotesk/SpaceGrotesk[wght].woff2?url";

import cls from "./Fonts.module.css";

type Props = {
  title: string;
  fontFamily: string;
  fallback: string;
  samples: { text: string; className?: string }[];
  knownMissing?: string[];
};

const weights = [400, 500, 700];

const sampleNames = [
  { text: "Ŝtem Ĥeemdam" },
  { text: "Ĵongeren Ĉentraal" },
  { text: "Ŧoekomst ĸ ŉ ŧ" },
  { text: "Ĝroen ĥ ĵ ĝ" },
];

function characterRange(first: number, last: number): string[] {
  return Array.from({ length: last - first + 1 }, (_, i) => String.fromCodePoint(first + i));
}

// All Teletex characters, and some others such as ĳ.
// Source: Logisch Ontwerp BRP, section 5.1.2 (tables 6 and 7), https://www.rvig.nl/lo-brp
const characterGroups = [
  { name: "Basic Latin", characters: characterRange(0x20, 0x7e) },
  { name: "Latin-1 Supplement", characters: characterRange(0xa1, 0xff) },
  { name: "Latin Extended-A", characters: characterRange(0x100, 0x17e) },
  { name: "Letterlike Symbols", characters: ["\u2126"] }, // ohm sign
];
const teletexCharacters = characterGroups.flatMap(({ characters }) => characters);

function codePoint(character: string): string {
  return `U+${character.charCodeAt(0).toString(16).toUpperCase().padStart(4, "0")}`;
}

// The same fonts at 200%, so characters from a fallback font have a different width
const wideFallbackFonts = `
  @font-face {
    font-family: "WideDMSans";
    src: url("${dmSansUrl}") format("woff2");
    font-weight: 100 1000;
    size-adjust: 200%;
  }
  @font-face {
    font-family: "WideSpaceGrotesk";
    src: url("${spaceGroteskUrl}") format("woff2");
    font-weight: 300 700;
    size-adjust: 200%;
  }
`;

const context = document.createElement("canvas").getContext("2d");

function measure(text: string, weight: number, fontFamily: string): TextMetrics {
  if (!context) {
    throw new Error("Canvas is not supported");
  }
  context.font = `${weight} 100px ${fontFamily}`;
  return context.measureText(text);
}

function isFromFallbackFont(character: string, weight: number, fontFamily: string, fallback: string): boolean {
  return (
    measure(character, weight, `${fontFamily}, ${fallback}`).width !==
    measure(character, weight, `${fontFamily}, Wide${fallback}`).width
  );
}

// If the font has no glyph for an accented letter, the browser combines the letter with a separate accent.
// At 100px, a misplaced accent extends at least 30px past the letter, a correct one at most 19px.
function hasMisplacedAccent(character: string, weight: number, fontFamily: string): boolean {
  const [letter, accent] = character.normalize("NFD");
  if (letter === undefined || accent === undefined) {
    return false;
  }
  const characterRight = measure(character, weight, fontFamily).actualBoundingBoxRight;
  const letterRight = measure(letter, weight, fontFamily).actualBoundingBoxRight;
  return characterRight - letterRight > 25;
}

async function expectAllCharacters({ fontFamily, fallback, knownMissing = [] }: Props) {
  for (const weight of weights) {
    for (const family of [fontFamily, fallback, `Wide${fallback}`]) {
      const loaded = await document.fonts.load(`${weight} 100px ${family}`, teletexCharacters.join(""));
      await expect(loaded, `${family} should be loaded`).toHaveLength(1);
    }

    const missing = teletexCharacters.filter((character) =>
      isFromFallbackFont(character, weight, fontFamily, fallback),
    );
    await expect(missing, `characters missing from ${fontFamily} at weight ${weight}`).toEqual(knownMissing);

    const misplacedAccents = teletexCharacters.filter((character) => hasMisplacedAccent(character, weight, fontFamily));
    await expect(misplacedAccents, `misplaced accents in ${fontFamily} at weight ${weight}`).toEqual([]);
  }
}

export const DMSans: StoryObj<Props> = {
  args: { title: "DM Sans", fontFamily: "DMSans", fallback: "SpaceGrotesk", samples: sampleNames },
  play: async ({ args }) => {
    await expectAllCharacters(args);

    for (const weight of weights) {
      // ĉ should have the same kerning as c
      const kernedWidth = measure("Tĉ", weight, "DMSans").width;
      const unkernedWidth = measure("T", weight, "DMSans").width + measure("ĉ", weight, "DMSans").width;
      await expect(kernedWidth, `kerning of Tĉ at weight ${weight}`).toBeLessThan(unkernedWidth - 1);
      await expect(kernedWidth, `width of Tĉ at weight ${weight}`).toBeCloseTo(measure("Tc", weight, "DMSans").width);
    }
  },
};

export const SpaceGrotesk: StoryObj<Props> = {
  args: { title: "Space Grotesk", fontFamily: "SpaceGrotesk", fallback: "DMSans", samples: sampleNames },
};

// Used for numbers, hash codes and certificates, which contain the name of a municipality
export const GeistMono: StoryObj<Props> = {
  args: {
    title: "Geist Mono",
    fontFamily: "GeistMono",
    fallback: "DMSans",
    samples: [
      { text: "0123456789", className: "font-number" },
      { text: "0123456789", className: "font-number-slashed-0" },
      { text: "Gemeente Súdwest-Fryslân" },
    ],
    knownMissing: ["Ĳ", "ĳ", "ĸ", "Ŀ", "ŀ", "ŉ"],
  },
};

export default {
  parameters: { controls: { disable: true } },
  play: async ({ args }) => {
    await expectAllCharacters(args);
  },
  render: ({ title, fontFamily, samples, knownMissing }) => (
    <div className={cls.fonts}>
      <style>{wideFallbackFonts}</style>
      <h1>{title}</h1>

      <section>
        <h2>Samples</h2>
        <div className={cls.samples} style={{ fontFamily }}>
          {weights.map((weight) => (
            <ul key={weight} style={{ fontWeight: weight }}>
              {samples.map(({ text, className }) => (
                <li key={`${text}-${className}`} className={className}>
                  {text}
                </li>
              ))}
            </ul>
          ))}
        </div>
      </section>

      {knownMissing && (
        <section>
          <h2>Not in this font</h2>
          <p>{knownMissing.join(" ")}</p>
        </section>
      )}

      {characterGroups.map(({ name, characters }) => (
        <section key={name}>
          <h2>{name}</h2>
          <ul className={cls.characters}>
            {characters.map((character) => (
              <li key={character}>
                <span className={cls.glyphs} style={{ fontFamily }}>
                  {weights.map((weight) => (
                    <span key={weight} style={{ fontWeight: weight }}>
                      {character}
                    </span>
                  ))}
                </span>
                <span className={cls.codePoint}>{codePoint(character)}</span>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  ),
} satisfies Meta<Props>;
