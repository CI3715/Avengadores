import { useEffect, useState, type FormEvent } from "react";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import { useVersionLibro } from "../../hooks/useCambiosLibro";
import { useCuentas } from "../../hooks/useCuentas";
import { consultarGastoPorCategoria } from "../../servicios/categorias";
import type { ErrorApp } from "../../tipos/errores";
import type { InformeGastoPorCategoria } from "../../tipos/sugerenciasTipos";
import { formatearFecha } from "../../utilidades/fechas";
import { mostrarMonto } from "../presupuestos/presentacionPresupuesto";
import DesgloseGastoPorCategoria, { DetalleTasasFaltantes } from "./DesgloseGastoPorCategoria";
import "../presupuestos/presupuestos.css";
import "./gastoPorCategoria.css";

interface FiltrosInforme {
  fechaInicio?: string;
  fechaFin?: string;
  cuentaId: string;
}

interface ResultadoInforme {
  filtros: FiltrosInforme;
  version: number;
  intento: number;
  informe: InformeGastoPorCategoria | null;
  error: ErrorApp | null;
}

const FILTROS_INICIALES: FiltrosInforme = { cuentaId: "" };
const esCero = (monto: string | null) => monto !== null && /^0(?:\.0+)?$/.test(monto);

export default function GastoPorCategoriaPantalla() {
  const { cuentas, cargando: cargandoCuentas, error: errorCuentas, recargar: recargarCuentas } = useCuentas();
  const version = useVersionLibro();
  const [filtros, setFiltros] = useState(FILTROS_INICIALES);
  const [edicion, setEdicion] = useState<Partial<FiltrosInforme>>({});
  const [resultado, setResultado] = useState<ResultadoInforme | null>(null);
  const [intento, setIntento] = useState(0);

  useEffect(() => {
    let vigente = true;
    consultarGastoPorCategoria({
      fechaInicio: filtros.fechaInicio,
      fechaFin: filtros.fechaFin,
      cuentaId: filtros.cuentaId || null,
    }).then(
      (informe) => {
        if (vigente) setResultado({ filtros, version, intento, informe, error: null });
      },
      (error: ErrorApp) => {
        if (vigente) setResultado({ filtros, version, intento, informe: null, error });
      },
    );
    return () => { vigente = false; };
  }, [filtros, version, intento]);

  const ultimoDelFiltro = resultado?.filtros === filtros ? resultado : null;
  const actual = ultimoDelFiltro?.version === version && ultimoDelFiltro.intento === intento ? ultimoDelFiltro : null;
  const informe = actual?.informe;
  const fechaInicio = edicion.fechaInicio ?? filtros.fechaInicio ?? ultimoDelFiltro?.informe?.desde ?? "";
  const fechaFin = edicion.fechaFin ?? filtros.fechaFin ?? ultimoDelFiltro?.informe?.hasta ?? "";
  const cuentaId = edicion.cuentaId ?? filtros.cuentaId;
  const sinGastos = informe && esCero(informe.total_gastos)
    && informe.categorias.every((fila) => esCero(fila.gasto_con_subcategorias));
  const mostrarDesglose = informe && (!sinGastos
    || informe.categorias.some((fila) => fila.archivada || fila.presupuesto));
  const variosMeses = informe && informe.desde.slice(0, 7) !== informe.hasta.slice(0, 7);

  function consultar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    const siguientes = { cuentaId, fechaInicio: fechaInicio || undefined, fechaFin: fechaFin || undefined };
    setEdicion({});
    if (siguientes.cuentaId !== filtros.cuentaId || siguientes.fechaInicio !== filtros.fechaInicio
      || siguientes.fechaFin !== filtros.fechaFin) {
      setFiltros(siguientes);
    } else if (actual?.error) {
      setIntento((anterior) => anterior + 1);
    }
  }

  function volverAlMesActual() {
    setEdicion({});
    setFiltros(FILTROS_INICIALES);
  }

  return (
    <>
      <CabeceraPagina titulo="Gasto por categoría" subtitulo="Consulta tus gastos por período y cuenta." />
      <div className="page-contenido">
        <section className="tarjeta informe-gasto-resumen" aria-labelledby="informe-gasto-total">
          <div className="informe-gasto-datos">
            <h2 id="informe-gasto-total" className="tarjeta-encabezado-titulo">Total de gastos</h2>
            {!actual && <p role="status" className="texto-explicativo">Cargando informe…</p>}
            {actual?.error && <MensajeError mensaje={actual.error.mensaje} onReintentar={() => setIntento((anterior) => anterior + 1)} />}
            {informe && (
              <>
                {informe.total_gastos === null
                  ? <p className="texto-explicativo">No disponible</p>
                  : <p className="monto informe-gasto-total">{mostrarMonto(informe.total_gastos, informe.moneda, informe.total_gastos_formateado)}</p>}
                <p className="texto-explicativo">
                  {formatearFecha(informe.desde)} – {formatearFecha(informe.hasta)} · Base {informe.moneda}
                </p>
                <DetalleTasasFaltantes tasas={informe.tasas_faltantes} />
              </>
            )}
          </div>
          <div className="informe-gasto-filtros">
            <form onSubmit={consultar} className="informe-gasto-formulario" aria-label="Filtros del informe" noValidate>
              <CampoFormulario etiqueta="Desde" htmlFor="informe-gasto-desde">
                <input id="informe-gasto-desde" type="date" value={fechaInicio} onChange={(e) => setEdicion({ ...edicion, fechaInicio: e.target.value })} />
              </CampoFormulario>
              <CampoFormulario etiqueta="Hasta" htmlFor="informe-gasto-hasta">
                <input id="informe-gasto-hasta" type="date" value={fechaFin} onChange={(e) => setEdicion({ ...edicion, fechaFin: e.target.value })} />
              </CampoFormulario>
              <CampoFormulario etiqueta="Cuenta" htmlFor="informe-gasto-cuenta">
                <select id="informe-gasto-cuenta" value={cuentaId} onChange={(e) => setEdicion({ ...edicion, cuentaId: e.target.value })}>
                  <option value="">Todas las cuentas</option>
                  {cuentas.map((cuenta) => <option key={cuenta.id} value={cuenta.id}>{cuenta.nombre} · {cuenta.moneda}</option>)}
                  {cuentaId && !cuentas.some((cuenta) => cuenta.id === cuentaId) && <option value={cuentaId}>Cuenta seleccionada</option>}
                </select>
              </CampoFormulario>
              <button type="submit" className="boton boton--primario">Consultar</button>
              {(filtros !== FILTROS_INICIALES || Object.keys(edicion).length > 0) && (
                <button type="button" className="boton boton--secundario" onClick={volverAlMesActual}>Restablecer filtros</button>
              )}
            </form>
            {cargandoCuentas && cuentas.length === 0 && <p role="status" className="texto-explicativo">Cargando cuentas…</p>}
            {errorCuentas && <MensajeError mensaje={errorCuentas.mensaje} onReintentar={recargarCuentas} />}
          </div>
        </section>

        {sinGastos && (
          <section className="tarjeta"><EstadoVacio titulo="No hay gastos netos para estos filtros" /></section>
        )}
        {variosMeses && (
          <p className="texto-explicativo">Los presupuestos mensuales se muestran al consultar fechas de un mismo mes.</p>
        )}
        {mostrarDesglose && informe && (
          <DesgloseGastoPorCategoria
            filas={informe.categorias}
            moneda={informe.moneda}
            cuentaFiltrada={informe.cuenta_id !== null}
          />
        )}
      </div>
    </>
  );
}
