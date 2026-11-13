// FormularioNuevaFuente.tsx — Mini formulario "Agregar fuente" dentro de la ventana "Registrar tasa de cambio".
// Muestra un campo para el nombre (ej. "Binance") con los botones "Agregar" y "Cancelar".
// Si la fuente ya existe con otras mayúsculas (ej. "bcv"), se elige la que ya estaba en vez de repetirla.
import { useState, type KeyboardEvent } from "react";

interface FormularioNuevaFuenteProps {
  onAgregar: (nombre: string) => void; // agrega la fuente y la deja elegida en el desplegable
  onCancelar: () => void;              // cierra el mini formulario sin agregar nada
}

function FormularioNuevaFuente({ onAgregar, onCancelar }: FormularioNuevaFuenteProps) {
  const [nombre, setNombre] = useState("");
  // Sin texto no hay nada que agregar: el botón queda apagado
  const vacio = nombre.trim() === "";

  // Enter agrega la fuente (sin enviar el formulario de la tasa) y Escape cancela
  function alPresionarTecla(evento: KeyboardEvent<HTMLInputElement>) {
    if (evento.key === "Enter") {
      evento.preventDefault();
      if (!vacio) onAgregar(nombre);
    }
    if (evento.key === "Escape") {
      evento.preventDefault();
      evento.stopPropagation(); // que Escape no cierre también la ventana de la tasa
      onCancelar();
    }
  }

  return (
    <div className="nueva-fuente">
      <label className="campo-etiqueta" htmlFor="nueva-fuente-nombre">
        Nombre de la nueva fuente
      </label>

      {/* Campo y botones en una misma fila */}
      <div className="nueva-fuente-fila">
        <input
          id="nueva-fuente-nombre"
          type="text"
          placeholder="Ej. Binance"
          value={nombre}
          onChange={(e) => setNombre(e.target.value)}
          onKeyDown={alPresionarTecla}
          autoFocus
        />
        <button type="button" className="boton boton--primario" onClick={() => onAgregar(nombre)} disabled={vacio}>
          Agregar
        </button>
        <button type="button" className="boton boton--secundario" onClick={onCancelar}>
          Cancelar
        </button>
      </div>

      <p className="campo-mensaje">Quedará guardada para tus próximas tasas al registrar esta.</p>
    </div>
  );
}

export default FormularioNuevaFuente
