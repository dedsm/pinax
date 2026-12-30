const told = new URLSearchParams(location.search)
for (const part of ['title', 'text', 'said']) document.getElementById(part).textContent = told.get(part)
document.querySelector('form').hidden = !told.get('text')
