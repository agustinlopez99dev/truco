// Versión web: no hay servidor. El juego corre en `worker.js` y las manos,
// las notas y el tanteador quedan guardados en este navegador.
(() => {
  const leer = (clave, vacio) => {
    try { return JSON.parse(localStorage.getItem(clave)) ?? vacio; } catch { return vacio; }
  };
  const guardar = (clave, valor) => {
    try { localStorage.setItem(clave, JSON.stringify(valor)); return true; } catch { return false; }
  };
  const historial = () => ({ manos: leer('truco-manos', []), marcas: leer('truco-marcas', []) });

  let worker = null, pedidos = 0;
  const esperando = new Map();

  function motor() {
    if (worker) return worker;
    worker = new Worker('worker.js');
    worker.onmessage = ({ data }) => {
      const pedido = esperando.get(data.id);
      esperando.delete(data.id);
      if (data.error) return pedido?.mal(new Error(data.error));
      if (data.historial) {
        const manos = leer('truco-manos', []);
        manos.push(data.historial);
        // El navegador tiene poco lugar: si se llena, se van las más viejas.
        while (manos.length > 1000 || (!guardar('truco-manos', manos) && manos.length > 1)) manos.shift();
      }
      guardar('truco-tanteador', data.tanteador);
      pedido?.ok(data.estado);
    };
    worker.onerror = e => esperando.forEach(p => p.mal(e));
    worker.postMessage({ tipo: 'abrir', tanteador: leer('truco-tanteador', [0, 0, 0]) });
    return worker;
  }

  window.juegoLocal = ruta => {
    if (ruta === '/historial.json') return Promise.resolve(historial());
    if (ruta.startsWith('/marcar/')) {
      const [id, ...nota] = ruta.slice('/marcar/'.length).split('/');
      const marcas = leer('truco-marcas', []);
      marcas.push({ id: Number(id), nota: decodeURIComponent(nota.join('/')) });
      return Promise.resolve({ ok: guardar('truco-marcas', marcas) });
    }
    return new Promise((ok, mal) => {
      const id = ++pedidos;
      esperando.set(id, { ok, mal });
      motor().postMessage({ id, ruta });
    });
  };

  // En el historial: bajar las manos para poder pasárselas a otro.
  const filtro = document.getElementById('solo');
  if (filtro) {
    const boton = document.createElement('button');
    boton.textContent = 'Descargar mis manos';
    boton.onclick = () => {
      const enlace = document.createElement('a');
      enlace.href = URL.createObjectURL(new Blob([JSON.stringify(historial())], { type: 'application/json' }));
      enlace.download = `truco-manos-${new Date().toISOString().slice(0, 10)}.json`;
      enlace.click();
      setTimeout(() => URL.revokeObjectURL(enlace.href), 1000);
    };
    filtro.closest('header').append(boton);
  }
})();
