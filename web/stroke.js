/**
 * Writes on a stroke of the brush: its name, and up to two lines beside it. The vermilion of a stroke that tells how
 * far something is runs as far as `level` says.
 */
export function write(stroke, name, first = '', second = '', level = 1) {
  const [title, one, two] = stroke.querySelectorAll('strong, .lines > *');
  title.textContent = name;
  one.textContent = first;
  two.textContent = second;
  stroke.style.setProperty('--level', level);
}
