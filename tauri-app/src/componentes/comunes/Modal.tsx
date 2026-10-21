// Modal.tsx — Ventana emergente reutilizable: título, subtítulo, botón cerrar (X), contenido y pie con acciones. Se cierra con Escape o clic fuera, salvo que "bloqueado" sea true (ej. mientras se guarda).
import { useEffect, type ReactNode } from "react";
import Icono from "./Icono";
import "./comunes.css";

interface ModalProps {
  titulo: string;
  subtitulo?: string;
  onCerrar: () => void;
  pie?: ReactNode;
  bloqueado?: boolean;
  children: ReactNode;
}

function Modal({ titulo, subtitulo, onCerrar, pie, bloqueado = false, children }: ModalProps) {
  useEffect(() => {
    function alPresionarTecla(evento: KeyboardEvent) {
      if (evento.key === "Escape" && !bloqueado) onCerrar();
    }
    window.addEventListener("keydown", alPresionarTecla);
    return () => window.removeEventListener("keydown", alPresionarTecla);
  }, [onCerrar, bloqueado]);

  return (
    <div
      className="modal-fondo"
      onMouseDown={(evento) => {
        // Solo cierra si el clic fue en el fondo oscuro, no dentro de la ventana.
        if (evento.target === evento.currentTarget && !bloqueado) onCerrar();
      }}
    >
      <div className="modal" role="dialog" aria-modal="true" aria-labelledby="modal-titulo">
        <header className="modal-cabecera">
          <div>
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

        <div className="modal-cuerpo">{children}</div>

        {pie && <footer className="modal-pie">{pie}</footer>}
      </div>
    </div>
  );
}

export default Modal
