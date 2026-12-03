import { useEffect, useMemo, useState, type FormEvent } from "react";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import Icono from "../../componentes/comunes/Icono";
import MensajeError from "../../componentes/comunes/MensajeError";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import { useAvisarCambioLibro, useVersionLibro } from "../../hooks/useCambiosLibro";
import { useCategorias } from "../../hooks/useCategorias";
import { useMonedaBase } from "../../hooks/useMonedaBase";
import { consultarPresupuestosMes } from "../../servicios/categorias";
import type { ErrorApp } from "../../tipos/errores";
import type { PresupuestoMesResumen } from "../../tipos/sugerenciasTipos";
import { opcionesCategoria } from "../categorias/opcionesCategoria";
import ModalPresupuesto, { type AccionPresupuesto } from "./ModalPresupuesto";
import PresupuestoTarjeta from "./PresupuestoTarjeta";
import { mostrarMes } from "./presentacionPresupuesto";
import "./presupuestos.css";

interface ConsultaMes {
  mes: string;
  version: number;
  intento: number;
  presupuestos: PresupuestoMesResumen[];
  error: ErrorApp | null;
}

const MESES = [
  "Enero", "Febrero", "Marzo", "Abril", "Mayo", "Junio",
  "Julio", "Agosto", "Septiembre", "Octubre", "Noviembre", "Diciembre",
];

function obtenerMesActual() {
  // Rust también determina el mes vigente con el reloj UTC.
  return new Date().toISOString().slice(0, 7);
}

export default function PresupuestosPantalla() {
  const [mesActual, setMesActual] = useState(obtenerMesActual);
  const [mesEntrada, setMesEntrada] = useState<string | null>(null);
  const [mesConsultado, setMesConsultado] = useState<string | null>(null);
  const [errorMes, setErrorMes] = useState<string | null>(null);
  const [resultado, setResultado] = useState<ConsultaMes | null>(null);
  const [intento, setIntento] = useState(0);
  const [accion, setAccion] = useState<AccionPresupuesto | null>(null);
  const [mensaje, setMensaje] = useState("");
  const version = useVersionLibro();
  const avisarCambioLibro = useAvisarCambioLibro();
  const { categorias, cargando: cargandoCategorias, error: errorCategorias, recargar: recargarCategorias } = useCategorias(true);
  const { monedaBase, cargando: cargandoMoneda, error: errorMoneda } = useMonedaBase();
  const periodo = mesConsultado ?? mesActual;
  const viendoActual = mesConsultado === null;
  const [anioActual, numeroMesActual] = mesActual.split("-");
  const [anioEntrada, numeroMesEntrada] = (mesEntrada ?? periodo).split("-");
  const opcionesAnio = useMemo(() => Array.from({ length: Number(anioActual) }, (_, indice) => {
    const anio = String(Number(anioActual) - indice).padStart(4, "0");
    return <option key={anio} value={anio}>{anio}</option>;
  }), [anioActual]);

  useEffect(() => {
    function revisarMes() {
      setMesActual(obtenerMesActual());
    }
    const reloj = window.setInterval(revisarMes, 60_000);
    window.addEventListener("focus", revisarMes);
    return () => {
      window.clearInterval(reloj);
      window.removeEventListener("focus", revisarMes);
    };
  }, []);

  useEffect(() => {
    let vigente = true;
    consultarPresupuestosMes(viendoActual ? {} : { anioMes: periodo }).then(
      (presupuestos) => {
        if (vigente) setResultado({ mes: periodo, version, intento, presupuestos, error: null });
      },
      (error: ErrorApp) => {
        if (vigente) setResultado({ mes: periodo, version, intento, presupuestos: [], error });
      },
    );
    return () => { vigente = false; };
  }, [periodo, viendoActual, version, intento]);

  const consulta = resultado?.mes === periodo && resultado.version === version && resultado.intento === intento
    ? resultado
    : null;
  const presupuestos = consulta?.presupuestos ?? [];
  const idsConPresupuesto = new Set(presupuestos.map((p) => p.categoria_id));
  const nombresCategorias = new Map(categorias.map((categoria) => [categoria.id, categoria.nombre]));
  const opciones = opcionesCategoria(categorias, "gasto").filter((opcion) => !idsConPresupuesto.has(opcion.id));
  const monedaDisponible = !cargandoMoneda && !errorMoneda && monedaBase !== null;
  const puedeCrear = consulta && !consulta.error && monedaDisponible && !cargandoCategorias && !errorCategorias && opciones.length > 0;

  function solicitarMes(mes: string | null, vigente: string) {
    setMesActual(vigente);
    setMesEntrada(null);
    setMesConsultado(mes);
    setErrorMes(null);
    setMensaje("");
    setIntento((anterior) => anterior + 1);
  }

  function volverAlMesActual() {
    solicitarMes(null, obtenerMesActual());
  }

  function consultar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    const vigente = obtenerMesActual();
    const solicitado = mesEntrada ?? mesConsultado ?? vigente;
    if (!/^\d{4}-(0[1-9]|1[0-2])$/.test(solicitado) || solicitado > vigente) {
      setErrorMes("Indica el mes actual o uno anterior (AAAA-MM).");
      return;
    }
    solicitarMes(solicitado === vigente ? null : solicitado, vigente);
  }

  function cambiarAnio(anio: string) {
    const mes = anio === anioActual && numeroMesEntrada > numeroMesActual ? numeroMesActual : numeroMesEntrada;
    setMesEntrada(`${anio}-${mes}`);
    setErrorMes(null);
  }

  function alGuardar(texto: string) {
    setAccion(null);
    setMensaje(texto);
    avisarCambioLibro("personal");
  }

  return (
    <>
      <CabeceraPagina titulo="Presupuestos" subtitulo="Define límites mensuales por categoría y consulta cuánto has gastado." />
      <div className="page-contenido">
        <section className="tarjeta presupuesto-periodo" aria-label="Mes del presupuesto">
          <form className="presupuesto-filtro" onSubmit={consultar} noValidate>
            <CampoFormulario etiqueta="Mes" htmlFor="presupuesto-mes" error={errorMes}>
              <select
                id="presupuesto-mes"
                value={numeroMesEntrada}
                onChange={(e) => { setMesEntrada(`${anioEntrada}-${e.target.value}`); setErrorMes(null); }}
              >
                {MESES.map((nombre, indice) => {
                  const mes = String(indice + 1).padStart(2, "0");
                  return <option key={mes} value={mes} disabled={anioEntrada === anioActual && mes > numeroMesActual}>{nombre}</option>;
                })}
              </select>
            </CampoFormulario>
            <CampoFormulario etiqueta="Año" htmlFor="presupuesto-anio">
              <select id="presupuesto-anio" value={anioEntrada} onChange={(e) => cambiarAnio(e.target.value)}>
                {opcionesAnio}
              </select>
            </CampoFormulario>
            <button type="submit" className="boton boton--secundario">Consultar</button>
          </form>
          {viendoActual ? (
            <button type="button" className="boton boton--primario" disabled={!puedeCrear} onClick={() => setAccion({ tipo: "definir" })}>
              <Icono nombre="mas" tamano={16} />
              Nuevo presupuesto
            </button>
          ) : (
            <button type="button" className="boton boton--secundario" onClick={volverAlMesActual}>Volver al mes actual</button>
          )}
        </section>

        <div className="presupuesto-periodo-titulo">
          <h2>{mostrarMes(periodo)}</h2>
          {!viendoActual && <span className="insignia insignia--neutra">Solo consulta</span>}
        </div>

        {mensaje && <p className="presupuesto-exito" role="status"><Icono nombre="check" tamano={16} />{mensaje}</p>}
        {!consulta && <p role="status" className="texto-explicativo">Cargando presupuestos…</p>}
        {consulta?.error && <MensajeError mensaje={consulta.error.mensaje} onReintentar={() => setIntento((anterior) => anterior + 1)} />}
        {viendoActual && errorCategorias && <MensajeError mensaje={errorCategorias.mensaje} onReintentar={recargarCategorias} />}
        {viendoActual && errorMoneda && <MensajeError mensaje={errorMoneda.mensaje} />}

        {consulta && !consulta.error && (presupuestos.length === 0 ? (
          <section className="tarjeta">
            <EstadoVacio
              titulo="No hay presupuestos para este mes"
              descripcion={viendoActual ? "Crea un límite para una categoría o subcategoría de gasto." : undefined}
            />
          </section>
        ) : (
          <div className="presupuestos-lista">
            {presupuestos.map((presupuesto) => (
              <PresupuestoTarjeta
                key={presupuesto.categoria_id}
                presupuesto={presupuesto}
                nombrePadre={presupuesto.padre_id ? nombresCategorias.get(presupuesto.padre_id) : undefined}
                mostrarAcciones={viendoActual && presupuesto.anio_mes === mesActual}
                monedaDisponible={monedaDisponible}
                onAccion={setAccion}
              />
            ))}
          </div>
        ))}
      </div>

      {accion && viendoActual && (
        <ModalPresupuesto
          accion={accion}
          opciones={opciones}
          monedaBase={monedaBase}
          onCerrar={() => setAccion(null)}
          onGuardar={alGuardar}
        />
      )}
    </>
  );
}
