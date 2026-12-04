import { useState, type FormEvent } from "react";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import Modal from "../../componentes/comunes/Modal";
import { archivarCategoria, eliminarCategoria, renombrarCategoria } from "../../servicios/categorias";
import { crearCategoria } from "../../servicios/categoriasServicio";
import type { CategoriaDto, TipoCategoria } from "../../tipos/categoria";
import type { ErrorApp } from "../../tipos/errores";

export type AccionCategoria =
  | { tipo: "crear"; padre?: CategoriaDto }
  | { tipo: "renombrar"; categoria: CategoriaDto }
  | { tipo: "archivar" | "eliminar"; categoria: CategoriaDto; tieneSubcategorias: boolean };

interface ModalCategoriaProps {
  accion: AccionCategoria;
  onCerrar: () => void;
  onGuardar: (mensaje: string) => void;
  onCambiarAccion: (accion: AccionCategoria) => void;
}

const ID_FORMULARIO = "formulario-categoria";

export default function ModalCategoria({ accion, onCerrar, onGuardar, onCambiarAccion }: ModalCategoriaProps) {
  const [nombre, setNombre] = useState(accion.tipo === "renombrar" ? accion.categoria.nombre : "");
  const [tipo, setTipo] = useState<TipoCategoria>("gasto");
  const [error, setError] = useState<ErrorApp | null>(null);
  const [guardando, setGuardando] = useState(false);

  const padre = accion.tipo === "crear" ? accion.padre : undefined;
  const usaNombre = accion.tipo === "crear" || accion.tipo === "renombrar";
  const etiqueta = accion.tipo === "crear" ? "Crear" : accion.tipo === "renombrar" ? "Renombrar"
    : accion.tipo === "archivar" ? "Archivar" : "Eliminar";
  // Rust identifica el rechazo de borrado por uso histórico en el campo «categoria».
  const ofrecerArchivo = accion.tipo === "eliminar" && error?.campo === "categoria" && !accion.categoria.archivada;

  async function enviar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (guardando) return;
    setError(null);
    setGuardando(true);
    try {
      switch (accion.tipo) {
        case "crear":
          await crearCategoria(padre ? { nombre, padre_id: padre.id } : { nombre, tipo });
          onGuardar(padre ? "Subcategoría creada." : "Categoría creada.");
          break;
        case "renombrar":
          await renombrarCategoria({ categoriaId: accion.categoria.id, nuevoNombre: nombre });
          onGuardar("Nombre actualizado.");
          break;
        case "archivar":
          await archivarCategoria({ categoriaId: accion.categoria.id });
          onGuardar("Categoría archivada.");
          break;
        case "eliminar":
          await eliminarCategoria({ categoriaId: accion.categoria.id });
          onGuardar("Categoría eliminada.");
          break;
      }
    } catch (e) {
      setError(e as ErrorApp);
    } finally {
      setGuardando(false);
    }
  }

  return (
    <Modal
      titulo={`${etiqueta} ${padre ? "subcategoría" : "categoría"}`}
      subtitulo={padre ? `De ${padre.nombre}. La subcategoría hereda el tipo de ${padre.tipo}.` : undefined}
      onCerrar={onCerrar}
      bloqueado={guardando}
      pie={
        <>
          <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={guardando} autoFocus={!usaNombre}>
            Cancelar
          </button>
          {ofrecerArchivo && (
            <button
              type="button"
              className="boton boton--primario"
              onClick={() => {
                setError(null);
                onCambiarAccion({ ...accion, tipo: "archivar" });
              }}
              disabled={guardando}
            >
              Archivar en su lugar
            </button>
          )}
          {!ofrecerArchivo && (
            <button
              type="submit"
              form={ID_FORMULARIO}
              className={`boton ${accion.tipo === "eliminar" ? "boton--peligro" : "boton--primario"}`}
              disabled={guardando}
            >
              {guardando ? "Guardando…" : etiqueta}
            </button>
          )}
        </>
      }
    >
      <form id={ID_FORMULARIO} className="categoria-formulario" onSubmit={enviar} noValidate>
        {error && (!usaNombre || error.campo !== "nombre") && <MensajeError mensaje={error.mensaje} />}
        {usaNombre && (
          <CampoFormulario etiqueta="Nombre" htmlFor="categoria-nombre" error={error?.campo === "nombre" ? error.mensaje : null}>
            <input
              id="categoria-nombre"
              value={nombre}
              onChange={(evento) => { setNombre(evento.target.value); setError(null); }}
              disabled={guardando}
              autoFocus
            />
          </CampoFormulario>
        )}
        {accion.tipo === "crear" && !padre && (
          <CampoFormulario etiqueta="Tipo" htmlFor="categoria-tipo">
            <select
              id="categoria-tipo"
              value={tipo}
              onChange={(evento) => setTipo(evento.target.value === "ingreso" ? "ingreso" : "gasto")}
              disabled={guardando}
            >
              <option value="gasto">Gasto</option>
              <option value="ingreso">Ingreso</option>
            </select>
          </CampoFormulario>
        )}
        {accion.tipo === "archivar" && (
          <p className="texto-explicativo">
            «{accion.categoria.nombre}» seguirá disponible para consultas históricas y quedará fuera de nuevos registros.
            {accion.tieneSubcategorias && " También se archivarán sus subcategorías."}
          </p>
        )}
        {accion.tipo === "eliminar" && !error && (
          <p className="texto-explicativo">¿Quieres eliminar «{accion.categoria.nombre}» del catálogo? Esta acción no se puede deshacer.</p>
        )}
      </form>
    </Modal>
  );
}
