/** A sheet of paper is put away with its cross, or with a press beside it. */
export function closes(sheet) {
  const beside = ({clientX: x, clientY: y}) => {
    const {left, top, right, bottom} = sheet.getBoundingClientRect();
    return x < left || x > right || y < top || y > bottom;
  };
  let began = false; // whoever draws a slider beyond the edge does not mean this
  sheet.addEventListener('pointerdown', event => { began = beside(event); });
  sheet.addEventListener('click', event => { if (began && event.target === sheet && beside(event)) sheet.close(); });
  sheet.querySelector('.close').onclick = () => sheet.close();
}
