const slider = document.querySelector('input')
const readout = document.querySelector('output')
function draw() {
  const value = slider.valueAsNumber
  readout.value = String(value)
  document.querySelectorAll('path').forEach((ray, i) => {
    ray.setAttribute('transform', 'rotate(' + (value - 50) * Math.sin(i * Math.PI / 12) + ' 0 -35)')
  })
}
slider.oninput = draw
draw()
