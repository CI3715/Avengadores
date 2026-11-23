// usePantallaCompleta.ts — Pantalla completa con el teclado. Se usa una sola vez, en App.tsx.
//  - F11 cambia entre pantalla completa y ventana normal.
//  - Escape también sale de pantalla completa, salvo que haya una ventana emergente o el menú de usuario abiertos:
//    en ese caso Escape solo los cierra (eso lo hacen Modal y MenuUsuario) y la pantalla completa se queda igual.
// Necesita los permisos core:window:allow-set-fullscreen y core:window:allow-is-fullscreen (src-tauri/capabilities).
// Fuera de Tauri (por ejemplo, abriendo la app en el navegador) no hace nada.
import { useEffect } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";

// true si hay algo abierto que Escape debe cerrar primero: una ventana emergente (Modal) o el menú de usuario
function hayAlgoAbierto(): boolean {
  return document.querySelector('[aria-modal="true"], [role="menu"]') !== null;
}

export function usePantallaCompleta() {
  useEffect(() => {
    async function alPresionarTecla(evento: KeyboardEvent) {
      const esF11 = evento.key === "F11";
      const esEscape = evento.key === "Escape";
      if (!esF11 && !esEscape) return;
      // Escape le pertenece a la ventana emergente o al menú abiertos
      if (esEscape && hayAlgoAbierto()) return;
      if (esF11) evento.preventDefault();

      try {
        const ventana = getCurrentWindow();
        const enPantallaCompleta = await ventana.isFullscreen();
        if (esF11) {
          await ventana.setFullscreen(!enPantallaCompleta);
        } else if (enPantallaCompleta) {
          await ventana.setFullscreen(false);
        }
      } catch (error) {
        // Sin Tauri o sin permiso: la app sigue igual; el detalle queda en la consola
        console.error("No se pudo cambiar la pantalla completa:", error);
      }
    }

    window.addEventListener("keydown", alPresionarTecla);
    return () => window.removeEventListener("keydown", alPresionarTecla);
  }, []);
}
