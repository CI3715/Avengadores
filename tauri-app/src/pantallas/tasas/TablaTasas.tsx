// TablaTasas.tsx — Sección "Tasas registradas" de la pantalla "Monedas y tasas" (RF-CAM-03, RF-CAM-06 versión básica):
// una fila por cada par + fuente con su tasa vigente (Fuente | Moneda | Valor | Variación | Fecha | papelera),
// filtros por par y por fuente, y el botón "Registrar tasa". Al hacer clic en una fila se abre el historial de esa fuente.
// La papelera elimina la tasa vigente (con confirmación); entonces pasa a ser vigente la anterior de esa misma fuente.
// El orden, el valor formateado y la variación los entrega el núcleo; aquí solo se agrupan y se muestran.
import { useState, type KeyboardEvent } from "react";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import FiltroDesplegable from "../../componentes/comunes/FiltroDesplegable";
import Icono from "../../componentes/comunes/Icono";
import InsigniaVariacion from "./InsigniaVariacion";
import ConfirmarEliminarTasa from "./ConfirmarEliminarTasa";
import { valorTasaParaMostrar } from "./valorTasa";
import { agruparTasas, claveFuente, variacionEsDeLaMismaFuente, type GrupoTasas } from "./gruposTasa";
import { formatearFecha } from "../../utilidades/fechas";
import type { TasaHistorialDto } from "../../tipos/tasa";
import type { MonedaDto } from "../../tipos/moneda";

interface TablaTasasProps {
  tasas: TasaHistorialDto[];         // tasas sin eliminar, en el orden del núcleo (de la vigente a la más antigua)
  monedas: MonedaDto[];              // para mostrar el símbolo de la moneda de destino
  idsUsadas: Set<string>;            // tasas que el núcleo usó en el patrimonio de hoy
  cargando: boolean;
  onRegistrar: () => void;           // abre la ventana "Registrar tasa de cambio"
  onAbrirGrupo: (grupo: GrupoTasas) => void; // abre el historial de esa fuente y par
  onEliminar: (tasaId: string) => Promise<void>;
}

// Texto de un par para mostrar, ej. "USD → VES"
function textoPar(origen: string, destino: string): string {
  return `${origen} → ${destino}`;
}

function TablaTasas({ tasas, monedas, idsUsadas, cargando, onRegistrar, onAbrirGrupo, onEliminar }: TablaTasasProps) {
  // Filtros elegidos ("" = todos)
  const [filtroPar, setFiltroPar] = useState("");
  const [filtroFuente, setFiltroFuente] = useState("");
  // Tasa que se pidió eliminar (null si la confirmación está cerrada)
  const [tasaAEliminar, setTasaAEliminar] = useState<TasaHistorialDto | null>(null);

  const grupos = agruparTasas(tasas);

  // Opciones de los filtros, sin repetir
  const pares = [...new Set(grupos.map((g) => `${g.origen}/${g.destino}`))].sort();
  const fuentes = [...new Map(grupos.map((g) => [claveFuente(g.fuente), g.fuente])).entries()];

  // Si lo elegido ya no existe (ej. se eliminó la última tasa), se vuelve a mostrar todo
  const parElegido = pares.includes(filtroPar) ? filtroPar : "";
  const fuenteElegida = fuentes.some(([clave]) => clave === filtroFuente) ? filtroFuente : "";

  const gruposAMostrar = grupos.filter(
    (g) =>
      (parElegido === "" || `${g.origen}/${g.destino}` === parElegido) &&
      (fuenteElegida === "" || claveFuente(g.fuente) === fuenteElegida),
  );

  // Símbolo de la moneda de destino (ej. "Bs."), por si el núcleo no envía el valor formateado
  function simboloDe(codigo: string): string {
    return monedas.find((m) => m.codigo === codigo)?.simbolo ?? codigo;
  }

  // La fila se abre también con Enter o espacio, para quien usa el teclado
  function alPresionarTecla(evento: KeyboardEvent, grupo: GrupoTasas) {
    if (evento.key === "Enter" || evento.key === " ") {
      evento.preventDefault();
      onAbrirGrupo(grupo);
    }
  }

  return (
    <section className="seccion-tasas">
      {/* Encabezado: título y descripción a la izquierda; filtros y "Registrar tasa" a la derecha */}
      <header className="seccion-encabezado">
        <div>
          <h2 className="seccion-titulo">Tasas registradas</h2>
          <p className="seccion-subtitulo">La tasa vigente de cada fuente. Toca una fila para ver su historial.</p>
        </div>
        <div className="seccion-acciones">
          {pares.length > 1 && (
            <FiltroDesplegable
              opciones={[
                { valor: "", etiqueta: "Todos los pares" },
                ...pares.map((par) => ({ valor: par, etiqueta: par.replace("/", " → ") })),
              ]}
              valor={parElegido}
              onCambiar={setFiltroPar}
              etiquetaAccesible="Filtrar por par de monedas"
            />
          )}
          {fuentes.length > 1 && (
            <FiltroDesplegable
              opciones={[
                { valor: "", etiqueta: "Todas las fuentes" },
                ...fuentes.map(([clave, fuente]) => ({ valor: clave, etiqueta: fuente })),
              ]}
              valor={fuenteElegida}
              onCambiar={setFiltroFuente}
              etiquetaAccesible="Filtrar por fuente"
            />
          )}
          <button type="button" className="boton boton--primario" onClick={onRegistrar}>
            <Icono nombre="mas" tamano={16} />
            Registrar tasa
          </button>
        </div>
      </header>

      {cargando && tasas.length === 0 && <p className="tasas-cargando">Cargando tasas…</p>}

      {/* Sin tasas todavía */}
      {!cargando && tasas.length === 0 && (
        <div className="tarjeta">
          <EstadoVacio
            titulo="Todavía no registras tasas"
            descripcion="Registra cuánto vale una moneda en otra, con su fecha y su fuente, para ver tu patrimonio en una sola moneda."
          />
        </div>
      )}

      {gruposAMostrar.length > 0 && (
        <div className="tarjeta tabla-tasas-tarjeta">
          {/* La tabla se puede desplazar de lado en pantallas angostas en vez de romperse */}
          <div className="tabla-tasas-contenedor">
            <table className="tabla-tasas">
              {/* Ancho fijo de cada columna (en tasas.css) */}
              <colgroup>
                <col className="col-fuente" />
                <col className="col-moneda" />
                <col className="col-valor" />
                <col className="col-variacion" />
                <col className="col-fecha" />
                <col className="col-accion" />
              </colgroup>
              <thead>
                <tr>
                  <th className="columna-izquierda">Fuente</th>
                  <th>Moneda</th>
                  <th>Valor</th>
                  <th>Variación</th>
                  <th>Fecha</th>
                  <th className="columna-derecha" aria-label="Acciones" />
                </tr>
              </thead>
              <tbody>
                {gruposAMostrar.map((grupo) => {
                  const vigente = grupo.tasas[0];
                  return (
                    <tr
                      key={grupo.clave}
                      className="tabla-tasas-fila"
                      tabIndex={0}
                      onClick={() => onAbrirGrupo(grupo)}
                      onKeyDown={(e) => alPresionarTecla(e, grupo)}
                      aria-label={`Ver historial de ${grupo.fuente}, ${textoPar(grupo.origen, grupo.destino)}`}
                    >
                      {/* Fuente, cuántas tasas tiene su historial y si se usa en el patrimonio */}
                      <td className="columna-izquierda">
                        <p className="tabla-tasas-fuente">{grupo.fuente}</p>
                        <p className="tabla-tasas-detalle">
                          {grupo.tasas.length} {grupo.tasas.length === 1 ? "tasa" : "tasas"} en el historial
                        </p>
                        {idsUsadas.has(vigente.id) && (
                          <span className="insignia insignia--neutra tabla-tasas-usada">
                            <Icono nombre="patrimonio" tamano={12} />
                            Usada en tu patrimonio
                          </span>
                        )}
                      </td>

                      <td>{textoPar(grupo.origen, grupo.destino)}</td>

                      {/* Cuántas unidades de destino vale 1 de origen */}
                      <td className="monto tabla-tasas-valor">
                        {valorTasaParaMostrar(vigente, simboloDe(grupo.destino))}
                      </td>

                      {/* Diferencia con la tasa anterior de la misma fuente ("—" si no hay) */}
                      <td>
                        {variacionEsDeLaMismaFuente(vigente, tasas) ? (
                          <InsigniaVariacion tasa={vigente} />
                        ) : (
                          <span className="tabla-tasas-sin-dato">—</span>
                        )}
                      </td>

                      <td>{formatearFecha(vigente.fecha)}</td>

                      {/* Papelera: elimina la tasa vigente; el clic no abre el historial */}
                      <td className="columna-derecha">
                        <button
                          type="button"
                          className="boton-icono"
                          onClick={(e) => {
                            e.stopPropagation();
                            setTasaAEliminar(vigente);
                          }}
                          onKeyDown={(e) => e.stopPropagation()}
                          aria-label={`Eliminar la tasa vigente de ${grupo.fuente}, ${textoPar(grupo.origen, grupo.destino)}`}
                          title="Eliminar tasa vigente"
                        >
                          <Icono nombre="papelera" />
                        </button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>

          <p className="tabla-tasas-nota">
            Cada fuente es una tasa distinta: la variación solo compara tasas de la misma fuente.
          </p>
        </div>
      )}

      {/* Confirmación antes de eliminar una tasa */}
      {tasaAEliminar && (
        <ConfirmarEliminarTasa
          tasa={tasaAEliminar}
          simboloDestino={simboloDe(tasaAEliminar.moneda_destino)}
          onEliminar={onEliminar}
          onCerrar={() => setTasaAEliminar(null)}
        />
      )}
    </section>
  );
}

export default TablaTasas
