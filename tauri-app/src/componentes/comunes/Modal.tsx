// Modal.tsx — Ventana emergente reutilizable: título, subtítulo, botón cerrar (X), contenido y pie con acciones. Se cierra con Escape o clic fuera, salvo que "bloqueado" sea true (ej. mientras se guarda).
import { useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import Icono from "./Icono";
import "./comunes.css";

interface ModalProps {
  titulo: string;
  subtitulo?: string;
  etiqueta?: string; // texto pequeño en mayúsculas encima del título (ej. "DIVISAS LOCALES")
  onCerrar: () => void;
  pie?: ReactNode;
  bloqueado?: boolean;
  clase?: string;    // clase extra para cambiar el aspecto de una ventana en particular (ej. "modal--sesion")
  children: ReactNode;
}

const DIALOGOS = '[role="dialog"][aria-modal="true"]';
const TABULABLES = "a[href], button, input, select, textarea, [tabindex]";

function Modal({ titulo, subtitulo, etiqueta, onCerrar, pie, bloqueado = false, clase, children }: ModalProps) {
  const tituloId = useId();
  const dialogoRef = useRef<HTMLDivElement>(null);
  // Los controles con autoFocus toman el foco al montarse. Guardamos antes el elemento de apertura.
  const [origenFoco] = useState(() => document.activeElement);

  useLayoutEffect(() => {
    const dialogo = dialogoRef.current;
    if (dialogo && !dialogo.contains(document.activeElement)) dialogo.focus();

    return () => {
      queueMicrotask(() => {
        // En StrictMode el efecto también se limpia con el mismo nodo todavía montado.
        if (dialogo?.isConnected || document.activeElement?.closest(DIALOGOS)) return;
        if (origenFoco instanceof HTMLElement && origenFoco.isConnected && !origenFoco.matches(":disabled")) {
          origenFoco.focus();
        }
      });
    };
  }, [origenFoco]);

  useEffect(() => {
    function alPresionarTecla(evento: KeyboardEvent) {
      const dialogo = dialogoRef.current;
      if (!dialogo || evento.defaultPrevented) return;
      const abiertos = document.querySelectorAll(DIALOGOS);
      if (abiertos[abiertos.length - 1] !== dialogo) return;

      if (evento.key === "Escape" && !bloqueado) {
        onCerrar();
      }
      if (evento.key !== "Tab") return;

      // Se consultan de nuevo porque los formularios habilitan y deshabilitan controles al guardar.
      const controles = Array.from(dialogo.querySelectorAll<HTMLElement>(TABULABLES)).filter(
        (control) => control.tabIndex >= 0 && !control.matches(":disabled")
          && control.getClientRects().length > 0 && getComputedStyle(control).visibility === "visible",
      );
      const posicion = controles.indexOf(document.activeElement as HTMLElement);
      const limite = evento.shiftKey ? 0 : controles.length - 1;
      if (posicion === -1 || posicion === limite) {
        evento.preventDefault();
        const siguiente = evento.shiftKey ? controles[controles.length - 1] : controles[0];
        (siguiente ?? dialogo).focus();
      }
    }

    window.addEventListener("keydown", alPresionarTecla);
    return () => window.removeEventListener("keydown", alPresionarTecla);
  }, [onCerrar, bloqueado]);

  return (
    //fondo oscuro
    <div
      className="modal-fondo"
      onMouseDown={(evento) => {
        // Solo cierra si el clic fue en el fondo oscuro, no dentro de la ventana.
        if (evento.target === evento.currentTarget && !bloqueado) {
          evento.preventDefault();
          onCerrar();
        }
      }}
    >
      {/*ventana modal*/}
      {/*se agregan los atributos role="dialog" y aria-modal="true" para accesibilidad, indicando que es un diálogo modal y que el contenido detrás de él no es accesible mientras está abierto*/}
      <div
        ref={dialogoRef}
        className={clase ? `modal ${clase}` : "modal"}
        role="dialog"
        aria-modal="true"
        aria-labelledby={tituloId}
        tabIndex={-1}
      >
      {/*cabecera con título, subtítulo y botón cerrar*/}
        <header className="modal-cabecera">
          <div>
            {etiqueta && <p className="modal-etiqueta">{etiqueta}</p>}
            <h2 id={tituloId}>{titulo}</h2>
            {subtitulo && <p className="modal-subtitulo">{subtitulo}</p>}
          </div>
          <button
            type="button"
            className="modal-cerrar"
            onClick={onCerrar}
            disabled={bloqueado}
            aria-label="Cerrar"
          >
            <Icono nombre="cerrar" />
          </button>
        </header>
        {/*cuerpo del modal con contenido dinámico*/}
        <div className="modal-cuerpo">{children}</div>
        {/*pie del modal con acciones opcionales*/}
        {pie && <footer className="modal-pie">{pie}</footer>}
      </div>
    </div>
  );
}

export default Modal
