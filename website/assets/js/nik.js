// Nik's mountains on the home page. This small file is all that loads with the
// page; the 3D part (assets/nik/) comes when the reader gets near it. Until
// then, and wherever it cannot run, a still picture stands there.

const PARTS = ["land", "async", "bridges", "cast", "film", "grow", "guard", "journey", "landmarks", "meadow", "nik-parts", "route", "run", "signs", "sound", "stuff", "sunlight", "terrain", "trees", "weight"];
const at = (path) => new URL(path, import.meta.url).href;

const section = document.getElementById("nik");
if (section) {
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
  // stays until they ask, and one yes holds for the next visits. Only some
  // browsers tell (Chrome on Android does); without a word the scene loads.
  const KEY = "nikaia-nik", line = navigator.connection;
  const agreed = () => {
    try {
      return localStorage.getItem(KEY) === "load";
    } catch {
      return false;
    }
  };
  const agree = () => {
    try {
      localStorage.setItem(KEY, "load");
    } catch {
      // Storage denied: asked again next time.
    }
    begin();
  };

  const begin = async () => {
    section.classList.remove("still");
    load.hidden = false;
    ask.hidden = true;
    bar.hidden = false;
    message.textContent = "Raising the mountains";
    // Every module at once; otherwise the browser finds them one after another.
    for (const file of [...PARTS.map((name) => `../nik/${name}.js`), "vendor/three-0.187.0.min.js"]) {
      const link = document.createElement("link");
      link.rel = "modulepreload";
      link.href = at(file);
      document.head.append(link);
    }
    try {
      const { open } = await import(at("../nik/land.js"));
      await open(section);
      load.hidden = true;
      for (const name of ["tools", "now"]) part(name).hidden = false;
      section.classList.add("live");
    } catch (error) {
      console.error(error);
      say("The 3D mountains could not be loaded. Please reload the page.");
    }
  };

  if (!document.createElement("canvas").getContext("webgl2") || !("DecompressionStream" in window)) {
    say("This is a still picture. The 3D mountains need a browser with WebGL 2.");
  } else if ((line?.saveData || line?.type === "cellular") && !agreed()) {
    say("");
    ask.hidden = false;
    ask.addEventListener("click", agree, { once: true });
  } else {
    const near = new IntersectionObserver((seen) => {
      if (!seen.some((one) => one.isIntersecting)) return;
      near.disconnect();
      begin();
    }, { rootMargin: "400px" });
    near.observe(section);
  }
}
