// Open-source LUTs the demos can load straight from their projects' GitHub repos. Every
// entry is redistributable under its stated licence, and raw.githubusercontent.com allows
// cross-origin fetches, so the page downloads the file from the source and copies nothing.
// Each licence was checked at the source (the repo's LICENSE or REUSE metadata).

const KDE = "https://raw.githubusercontent.com/KDE/kdenlive/master/data/luts/";
const OCIO = "https://raw.githubusercontent.com/AcademySoftwareFoundation/OpenColorIO/main/tests/data/files/";
const COLOUR = "https://raw.githubusercontent.com/colour-science/colour/develop/colour/io/luts/tests/resources/";

const kdenlive = { by: "Kdenlive (KDE)", license: "CC0-1.0", source: "https://github.com/KDE/kdenlive/tree/master/data/luts" };
const ocio = { by: "OpenColorIO test files", license: "BSD-3-Clause", source: "https://github.com/AcademySoftwareFoundation/OpenColorIO/tree/main/tests/data/files" };
const colour = { by: "colour-science test files", license: "BSD-3-Clause", source: "https://github.com/colour-science/colour/tree/develop/colour/io/luts/tests/resources" };

export const OPEN_LUTS = [
  { group: "Looks", id: "teal-orange", name: "Teal orange", url: KDE + "TEAL_ORANGE.cube", ...kdenlive,
    note: "16³. Some outputs are negative, which lut-rs keeps and the display clamps." },
  { group: "Looks", id: "cinematic", name: "Cinematic", url: KDE + "CINEMATIC.cube", ...kdenlive, note: "16³." },
  { group: "Looks", id: "blue-tint", name: "Blue tint", url: KDE + "BLUE_TINT.cube", ...kdenlive, note: "33³." },
  { group: "Looks", id: "green-tint", name: "Green tint", url: KDE + "GREEN_TINT.cube", ...kdenlive, note: "33³." },
  { group: "Looks", id: "obs-grayscale", name: "Grayscale", by: "OBS Studio", license: "GPL-2.0",
    url: "https://raw.githubusercontent.com/obsproject/obs-studio/master/plugins/obs-filters/data/LUTs/grayscale.cube",
    source: "https://github.com/obsproject/obs-studio/tree/master/plugins/obs-filters/data/LUTs", note: "32³." },
  { group: "Camera and display", id: "logc-to-709", name: "ARRI LogC to Rec.709 (tiny)", url: COLOUR + "resolve_cube/LogC_Video.cube", ...colour,
    note: "A 1D shaper plus a 4³ table. It expects LogC input, so an ordinary photo comes out too contrasty. The GPU page cannot use it: lut-rs v0.1 does not export shapers." },
  { group: "Camera and display", id: "pbr-neutral", name: "Khronos PBR Neutral", by: "Khronos Group", license: "Apache-2.0",
    url: "https://raw.githubusercontent.com/KhronosGroup/ToneMapping/main/PBR_Neutral/pbrNeutral.cube",
    source: "https://github.com/KhronosGroup/ToneMapping/tree/main/PBR_Neutral",
    note: "57³, 5.5 MB. A tone mapper that expects its own encoded input, not a look, so a photo will look wrong." },
  { group: "Parser test files", id: "ocio-resolve-1d3d", name: "OCIO resolve_1d3d", url: OCIO + "resolve_1d3d.cube", ...ocio,
    note: "Resolve layout: a 1D shaper plus a 3D table, with LUT_3D_INPUT_RANGE 0 4." },
  { group: "Parser test files", id: "ocio-iridas-3d", name: "OCIO iridas_3d", url: OCIO + "iridas_3d.cube", ...ocio,
    note: "2³ with a different domain per channel." },
  { group: "Parser test files", id: "colour-shaper-3d", name: "colour-science shaper + 3D", url: COLOUR + "resolve_cube/Three_Dimensional_Table_With_Shaper.cube", ...colour,
    note: "Resolve layout: a 1D shaper plus a 3D table." },
  { group: "Parser test files", id: "colour-demo-1d", name: "colour-science Demo (1D)", url: COLOUR + "iridas_cube/Demo.cube", ...colour,
    note: "A 1D table of size 3 with a domain of 1, 2 and 3. The GPU page has no 3D table to use." },
];

/// The entry with this id, or undefined.
export const findOpenLut = (id) => OPEN_LUTS.find((l) => l.id === id);

/// The file name an entry's URL ends in.
export const fileName = (l) => decodeURIComponent(l.url.split("/").pop());

const cache = new Map();
/// Fetches an entry's text from its source repo (once per page).
export async function fetchOpenLut(l) {
  if (!cache.has(l.url)) {
    const r = await fetch(l.url);
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    cache.set(l.url, await r.text());
  }
  return cache.get(l.url);
}

// Fills `select` with the list and calls `onFile(file)` with a File of the fetched text when
// one is picked; `info` shows who made it, the licence, a link to the source and a link to
// the inspector. A `?lut=<id>` in the page's URL picks that entry on load.
export function mountOpenLuts(select, info, onFile) {
  select.innerHTML = '<option value="">Open-source LUTs…</option>';
  const groups = new Map();
  for (const l of OPEN_LUTS) {
    if (!groups.has(l.group)) {
      const g = document.createElement("optgroup"); g.label = l.group;
      groups.set(l.group, g); select.append(g);
    }
    const o = document.createElement("option"); o.value = l.id; o.textContent = l.name;
    groups.get(l.group).append(o);
  }
  const link = (href, text) => {
    const a = document.createElement("a");
    a.href = href; a.textContent = text;
    if (href.startsWith("http")) { a.target = "_blank"; a.rel = "noopener"; }
    return a;
  };
  select.onchange = async () => {
    const l = findOpenLut(select.value);
    if (!l) { info.textContent = ""; return; }
    const name = fileName(l);
    info.innerHTML = "";
    const line = document.createElement("div");
    line.append(`${l.by} · ${l.license} · `, link(l.source, "source ↗"), " · ",
                link(`inspect.html?lut=${l.id}`, "inspect"));
    const note = document.createElement("div"); note.textContent = l.note;
    const status = document.createElement("div"); status.textContent = `Fetching ${name}…`;
    info.append(line, note, status);
    try {
      const text = await fetchOpenLut(l);
      status.textContent = "";
      await onFile(new File([text], name, { type: "text/plain" }));
    } catch (e) {
      status.textContent = `Could not fetch ${name}: ${e.message}`;
    }
  };
  const wanted = new URLSearchParams(location.search).get("lut");
  if (findOpenLut(wanted)) queueMicrotask(() => { select.value = wanted; select.onchange(); });
  // A preset or a local file replaces the pick.
  return () => { select.value = ""; info.textContent = ""; };
}
