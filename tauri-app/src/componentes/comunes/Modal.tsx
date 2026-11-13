// Modal.tsx — Ventana emergente reutilizable: título, subtítulo, botón cerrar (X), contenido y pie con acciones. Se cierra con Escape o clic fuera, salvo que "bloqueado" sea true (ej. mientras se guarda).
import { useEffect, type ReactNode } from "react";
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

function Modal({ titulo, subtitulo, etiqueta, onCerrar, pie, bloqueado = false, clase, children }: ModalProps) {
  //precionas la tecla Escape para cerrar; se quita el listener al desmontar el modal
  useEffect(() => {
    function alPresionarTecla(evento: KeyboardEvent) {
      if (evento.key === "Escape" && !bloqueado) onCerrar();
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
        if (evento.target === evento.currentTarget && !bloqueado) onCerrar();
      }}
    >
      {/*ventana modal*/}
      {/*se agregan los atributos role="dialog" y aria-modal="true" para accesibilidad, indicando que es un diálogo modal y que el contenido detrás de él no es accesible mientras está abierto*/}
      <div className={clase ? `modal ${clase}` : "modal"} role="dialog" aria-modal="true" aria-labelledby="modal-titulo">
      {/*cabecera con título, subtítulo y botón cerrar*/}
        <header className="modal-cabecera">
          <div>
            {etiqueta && <p className="modal-etiqueta">{etiqueta}</p>}
            <h2 id="modal-titulo">{titulo}</h2>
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
