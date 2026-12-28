// Nik's worlds: the evening by the fire on the home page, a file of the compiler
// on /nik/ and a sorting program on /nik/sort/; `data-world` of the section says
// which. This small file is all that loads with the page; the 3D part
// (assets/nik/) comes when the reader gets near it. Until then, and wherever it
// cannot run, a still picture stands there.

const LAND = {
  file: "world/world",
  parts: ["bridges", "check", "cranes", "evaluate", "film", "ground", "labels", "landmarks", "meadow", "monitor", "network", "parts", "plant", "play", "range", "run", "shapes", "story", "stuff", "sunlight", "terrain", "trains", "trees", "ways", "weight", "world"].map((name) => `world/${name}`).concat("nik-parts"),
  wait: "The mountains are growing",
  name: "3D landscape",
};
const WORLDS = {
  compiler: LAND,
  sort: LAND,
  evening: {
    file: "evening",
    parts: ["evening", "acts", "cast", "figures", "light", "nik-parts", "noises", "plates", "shapes", "things"],
    wait: "Lighting the fire",
    name: "3D room",
  },
};
const at = (path) => new URL(path, import.meta.url).href;

const section = document.getElementById("nik");
if (section) {
  const { file: main, parts, wait, name: called } = WORLDS[section.dataset.world];
  const part = (name) => section.querySelector(`#nik-${name}`);
  const load = part("load"), message = part("message"), bar = part("bar"), ask = part("ask");

  // `still`: only the picture, without the empty room for the desk below it.
  const say = (text) => {
    section.classList.add("still");
    load.hidden = false;
    bar.hidden = ask.hidden = true;
    message.textContent = text;
  };

  // Mobile data and "save data" are the reader's to spend: there the picture
  // stays until they ask. Only some browsers tell (Chrome on Android does);
  // without a word the 3D part loads. Nothing is stored (datenschutz.md, 4).
  const line = navigator.connection;

  const begin = async () => {
    section.classList.remove("still");
    load.hidden = false;
    ask.hidden = true;
    bar.hidden = false;
    message.textContent = wait;
    // Every module at once; otherwise the browser finds them one after another.
    for (const file of [...parts.map((name) => `../nik/${name}.js`), "vendor/three-0.187.0.min.js"]) {
      const link = document.createElement("link");
      link.rel = "modulepreload";
      link.href = at(file);
      document.head.append(link);
    }
    try {
      const { open } = await import(at(`../nik/${main}.js`));
      await open(section);
      load.hidden = true;
      for (const one of section.querySelectorAll(".nik-later")) one.hidden = false;
      section.classList.add("live");
    } catch (error) {
      console.error(error);
      say(`The ${called} could not be loaded. Please reload the page.`);
    }
  };

  if (!document.createElement("canvas").getContext("webgl2") || !("DecompressionStream" in window)) {
    say(`This is a still picture. The ${called} would need a browser with WebGL 2.`);
  } else if (line?.saveData || line?.type === "cellular") {
    say("");
    ask.hidden = false;
    ask.addEventListener("click", begin, { once: true });
  } else {
    const near = new IntersectionObserver((seen) => {
      if (!seen.some((one) => one.isIntersecting)) return;
      near.disconnect();
      begin();
    }, { rootMargin: "400px" });
    near.observe(section);
  }
}
