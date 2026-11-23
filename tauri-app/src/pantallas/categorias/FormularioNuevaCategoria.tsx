// FormularioNuevaCategoria.tsx — Mini formulario para crear una categoría personalizada sin salir de la ventana de movimiento (RF-LIB-07).
// Muestra un campo de nombre con los botones "Crear" y "Cancelar". La categoría se crea del mismo tipo que el movimiento
// que se está anotando (gasto o ingreso). El rechazo por nombre vacío o repetido lo decide el núcleo; aquí solo se muestra el mensaje.
import { useState, type KeyboardEvent } from "react";
import Icono from "../../componentes/comunes/Icono";
import type { CategoriaDto, CrearCategoriaPayload, TipoCategoria } from "../../tipos/categoria";
import type { ErrorApp } from "../../tipos/errores";
import "./formularioNuevaCategoria.css";

interface FormularioNuevaCategoriaProps {
  tipo: TipoCategoria;                         // gasto o ingreso, según el movimiento que se está anotando
  onCrear: (payload: CrearCategoriaPayload) => Promise<CategoriaDto>; // crea la categoría en el núcleo
  onCreada: (categoria: CategoriaDto) => void; // avisa la categoría creada para dejarla seleccionada
  onCancelar: () => void;                      // cierra el mini formulario sin crear nada
}

function FormularioNuevaCategoria({ tipo, onCrear, onCreada, onCancelar }: FormularioNuevaCategoriaProps) {
  const [nombre, setNombre] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [guardando, setGuardando] = useState(false);

  // Envía el nombre y el tipo al núcleo; si lo acepta, avisa la categoría creada
  async function crear() {
    setError(null);
    setGuardando(true);
    try {
      const categoria = await onCrear({ nombre, tipo });
      onCreada(categoria);
    } catch (e) {
      setError((e as ErrorApp).mensaje);
    } finally {
      setGuardando(false);
    }
  }

  // Enter crea la categoría (sin enviar el formulario del movimiento) y Escape cancela
  function alPresionarTecla(evento: KeyboardEvent<HTMLInputElement>) {
    if (evento.key === "Enter") {
      evento.preventDefault();
      if (!guardando) crear();
    }
    if (evento.key === "Escape") {
      evento.preventDefault();
      evento.stopPropagation(); // que Escape no cierre también la ventana del movimiento
      onCancelar();
    }
  }

  return (
    <div className="nueva-categoria">
      <label className="campo-etiqueta" htmlFor="nueva-categoria-nombre">
        Nombre de la nueva categoría de {tipo}
      </label>

      {/* Campo y botones en una misma fila */}
      <div className="nueva-categoria-fila">
        <input
          id="nueva-categoria-nombre"
          type="text"
          placeholder="Ej.: Mascotas"
          value={nombre}
          onChange={(e) => {
            setNombre(e.target.value);
            setError(null);
          }}
          onKeyDown={alPresionarTecla}
          disabled={guardando}
          autoFocus
        />
        <button type="button" className="boton boton--primario" onClick={crear} disabled={guardando}>
          {guardando ? "Creando…" : "Crear"}
        </button>
        <button type="button" className="boton boton--secundario" onClick={onCancelar} disabled={guardando}>
          Cancelar
        </button>
      </div>

      {/* Mensaje del núcleo si rechazó el nombre (vacío o repetido) */}
      {error && (
        <p className="campo-mensaje campo-mensaje--error" role="alert">
          <Icono nombre="alerta" tamano={14} />
          {error}
        </p>
      )}
    </div>
  );
}

export default FormularioNuevaCategoria
