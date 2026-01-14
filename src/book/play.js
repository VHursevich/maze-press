for (const sheet of document.querySelectorAll('.puzzle')) {
  const parent = JSON.parse(sheet.dataset.tree)
  const width = Number(sheet.dataset.width)
  const board = sheet.querySelector('.board')
  const svg = board.querySelector('svg')
  const undo = sheet.querySelector('.undo')
  const reset = sheet.querySelector('.reset')
  const status = sheet.querySelector('output')
  const path = [0]
  const x = cell => 30 + 20 * (cell % width)
  const y = cell => 30 + 20 * Math.floor(cell / width)

  function pencil(tag, properties) {
    const element = document.createElementNS(svg.namespaceURI, tag)
    element.classList.add('pencil')
    for (const [k,v] of Object.entries(properties)) element.setAttribute(k, v)
    svg.append(element)
    return element
  }
  const route = pencil('polyline', {fill:'none', stroke:'#077460', 'stroke-width':3})
  const cursor = pencil('circle', {r:6, fill:'#077460', stroke:'white', 'stroke-width':2})

  function render() {
    const here = path.at(-1)
    route.setAttribute('points', path.map(cell => x(cell) + ',' + y(cell)).join(' '))
    cursor.setAttribute('cx', x(here))
    cursor.setAttribute('cy', y(here))
    const finished = here === parent.length - 1
    const moves = path.length - 1
    status.value = (finished ? 'Solved · ' : '') + moves + (moves === 1 ? ' step' : ' steps')
    undo.disabled = reset.disabled = !moves
  }

  function step(next) {
    const here = path.at(-1)
    if (next === here || next < 0 || next >= parent.length) return
    if (parent[next] !== here && parent[here] !== next) return
    // A tree has a unique route to every cell, so moving to the
    // previous cell simply erases the last pencilled segment.
    if (path.at(-2) === next) path.pop()
    else path.push(next)
    render()
  }

  board.addEventListener('keydown', event => {
    const d = {ArrowLeft:-1, ArrowRight:1, ArrowUp:-width, ArrowDown:width}[event.key]
    if (!d || event.metaKey || event.altKey || event.ctrlKey) return
    event.preventDefault()
    step(path.at(-1) + d)
  })
  svg.addEventListener('click', event => {
    const point = new DOMPoint(event.clientX,event.clientY).matrixTransform(svg.getScreenCTM().inverse())
    const col = Math.floor(point.x / 20) - 1
    const row = Math.floor(point.y / 20) - 1
    if (col >= 0 && col < width && row >= 0) step(row * width + col)
    board.focus({preventScroll:true})
  })
  undo.onclick = () => { if (path.length > 1) path.pop(); render() }
  reset.onclick = () => { path.length = 1; render() }
  render()
  sheet.classList.add('ready')
}
