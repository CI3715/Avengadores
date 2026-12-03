import { useState } from "react";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import FiltroOpciones from "../../componentes/comunes/FiltroOpciones";
import Icono from "../../componentes/comunes/Icono";
import MensajeError from "../../componentes/comunes/MensajeError";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import { useAvisarCambioLibro } from "../../hooks/useCambiosLibro";
import { useCategorias } from "../../hooks/useCategorias";
import type { CategoriaDto, TipoCategoria } from "../../tipos/categoria";
import ModalCategoria, { type AccionCategoria } from "./ModalCategoria";
import "./categorias.css";

const VISTAS = [
  { valor: "activas", etiqueta: "Activas" },
  { valor: "archivadas", etiqueta: "Archivadas" },
];

interface FilaCategoriaProps {
  categoria: CategoriaDto;
  soloContexto?: boolean;
  tieneSubcategorias?: boolean;
  onAccion: (accion: AccionCategoria) => void;
}

function FilaCategoria({ categoria, soloContexto, tieneSubcategorias = false, onAccion }: FilaCategoriaProps) {
  const activa = !categoria.archivada;

  return (
    <div className="categoria-fila">
      <div className="categoria-nombre">
        <strong>{categoria.nombre}</strong>
        {!categoria.es_personalizada && <span className="insignia insignia--base">De fábrica</span>}
        {categoria.archivada && <span className="insignia insignia--neutra">Archivada</span>}
        {categoria.tiene_nombre_duplicado && (
          <span className="insignia insignia--sube">Nombre en conflicto</span>
        )}
      </div>
      {!soloContexto && (
        <div className="categoria-acciones" role="group" aria-label={`Acciones de ${categoria.nombre}`}>
          {activa && !categoria.padre_id && (
            <button type="button" className="boton boton--secundario" onClick={() => onAccion({ tipo: "crear", padre: categoria })}>
              <Icono nombre="mas" tamano={14} />
              Subcategoría
            </button>
          )}
          {categoria.es_personalizada && (
            <>
              {activa && (
                <>
                  <button type="button" className="boton boton--secundario" onClick={() => onAccion({ tipo: "renombrar", categoria })}>
                    Renombrar
                  </button>
                  <button type="button" className="boton boton--secundario" onClick={() => onAccion({ tipo: "archivar", categoria, tieneSubcategorias })}>
                    Archivar
                  </button>
                </>
              )}
              <button type="button" className="boton boton--secundario" onClick={() => onAccion({ tipo: "eliminar", categoria, tieneSubcategorias })}>
                Eliminar
              </button>
            </>
          )}
        </div>
      )}
    </div>
  );
}

interface ListaCategoriasProps {
  categorias: CategoriaDto[];
  tipo: TipoCategoria;
  archivadas: boolean;
  onAccion: FilaCategoriaProps["onAccion"];
}

function ListaCategorias({ categorias, tipo, archivadas, onAccion }: ListaCategoriasProps) {
  const titulo = tipo === "gasto" ? "Gastos" : "Ingresos";
  const delTipo = categorias.filter((categoria) => categoria.tipo === tipo);
  const porId = new Map(delTipo.map((categoria) => [categoria.id, categoria]));
  const hijasPorPadre = new Map<string, CategoriaDto[]>();
  const raices: CategoriaDto[] = [];

  for (const categoria of delTipo) {
    const padre = categoria.padre_id;
    if (padre && porId.has(padre)) {
      const hijas = hijasPorPadre.get(padre) ?? [];
      hijas.push(categoria);
      hijasPorPadre.set(padre, hijas);
    } else {
      raices.push(categoria);
    }
  }

  const grupos = raices.flatMap((raiz) => {
    const hijas = hijasPorPadre.get(raiz.id) ?? [];
    const visibles = hijas.filter((hija) => hija.archivada === archivadas);
    // Una subcategoría archivada puede seguir teniendo un padre activo.
    if (raiz.archivada !== archivadas && visibles.length === 0) return [];
    return [{ raiz, visibles, tieneSubcategorias: hijas.length > 0 }];
  });

  return (
    <section className="tarjeta categorias-lista" aria-labelledby={`categorias-${tipo}`}>
      <h2 id={`categorias-${tipo}`} className="tarjeta-encabezado-titulo">{titulo}</h2>
      {grupos.length === 0 ? (
        <EstadoVacio titulo={`No hay categorías de ${tipo} ${archivadas ? "archivadas" : "activas"}`} />
      ) : (
        <ul className="categorias-raices">
          {grupos.map(({ raiz, visibles, tieneSubcategorias }) => (
            <li key={raiz.id}>
              <FilaCategoria
                categoria={raiz}
                soloContexto={raiz.archivada !== archivadas}
                tieneSubcategorias={tieneSubcategorias}
                onAccion={onAccion}
              />
              {visibles.length > 0 && (
                <ul className="categorias-hijas" aria-label={`Subcategorías de ${raiz.nombre}`}>
                  {visibles.map((hija) => (
                    <li key={hija.id}><FilaCategoria categoria={hija} onAccion={onAccion} /></li>
                  ))}
                </ul>
              )}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

export default function CategoriasPantalla() {
  const { categorias, cargando, error, recargar } = useCategorias(true);
  const avisarCambioLibro = useAvisarCambioLibro();
  const [vista, setVista] = useState("activas");
  const [accion, setAccion] = useState<AccionCategoria | null>(null);
  const [mensaje, setMensaje] = useState("");
  const archivadas = vista === "archivadas";

  function abrirAccion(siguiente: AccionCategoria) {
    setMensaje("");
    setAccion(siguiente);
  }

  function alGuardar(resultado: string) {
    setAccion(null);
    setMensaje(resultado);
    avisarCambioLibro("personal");
  }

  return (
    <>
      <CabeceraPagina titulo="Categorías" subtitulo="Organiza tus ingresos y gastos con categorías y subcategorías." />

      <div className="page-contenido">
        <div className="categorias-controles">
          <FiltroOpciones opciones={VISTAS} valor={vista} onCambiar={setVista} etiquetaAccesible="Estado de las categorías" />
          <button type="button" className="boton boton--primario" onClick={() => abrirAccion({ tipo: "crear" })}>
            <Icono nombre="mas" tamano={16} />
            Nueva categoría
          </button>
        </div>

        <div role="status">
          {mensaje && <p className="categorias-exito"><Icono nombre="check" tamano={16} />{mensaje}</p>}
          {cargando && <p className="texto-explicativo">Cargando categorías…</p>}
        </div>
        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}

        {((!cargando && !error) || categorias.length > 0) && (
          <>
            <ListaCategorias categorias={categorias} tipo="gasto" archivadas={archivadas} onAccion={abrirAccion} />
            <ListaCategorias categorias={categorias} tipo="ingreso" archivadas={archivadas} onAccion={abrirAccion} />
          </>
        )}
      </div>

      {accion && (
        <ModalCategoria key={accion.tipo} accion={accion} onCerrar={() => setAccion(null)} onGuardar={alGuardar} onCambiarAccion={setAccion} />
      )}
    </>
  );
}
