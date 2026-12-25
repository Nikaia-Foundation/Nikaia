// The land is worked out beside the page, in a worker, so that scrolling stays
// smooth while the mountains grow. In: the program's tree, the number of cells
// and the direction to the sun. Out: the map, the heights what is drawn, and
// the grain of the ground.
import { layOut, grow, relief, grain } from "./terrain.js";

onmessage = ({ data: { data, cells, toSun } }) => {
  const map = layOut(data), field = grow(map, cells), shape = relief(field, toSun);
  const noise = grain();
  postMessage({ map, field, shape, noise }, [noise, field.height, field.near, ...Object.values(shape)].map((list) => list.buffer));
};
