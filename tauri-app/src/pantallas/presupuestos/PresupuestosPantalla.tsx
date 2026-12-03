import { useEffect, useState, type FormEvent } from "react";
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
  mes: string | null;
  version: number;
  intento: number;
  presupuestos: PresupuestoMesResumen[];
  error: ErrorApp | null;
}

export default function PresupuestosPantalla() {
  const mesActual = new Date().toISOString().slice(0, 7);
  const [mesEntrada, setMesEntrada] = useState(mesActual);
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

  useEffect(() => {
    let vigente = true;
    consultarPresupuestosMes({ anioMes: mesConsultado ?? undefined }).then(
      (presupuestos) => {
        if (vigente) setResultado({ mes: mesConsultado, version, intento, presupuestos, error: null });
      },
      (error: ErrorApp) => {
        if (vigente) setResultado({ mes: mesConsultado, version, intento, presupuestos: [], error });
      },
    );
    return () => { vigente = false; };
  }, [mesConsultado, version, intento]);

  const consulta = resultado?.mes === mesConsultado && resultado.version === version && resultado.intento === intento
    ? resultado
    : null;
  const presupuestos = consulta?.presupuestos ?? [];
  const idsConPresupuesto = new Set(presupuestos.map((p) => p.categoria_id));
  const nombresCategorias = new Map(categorias.map((categoria) => [categoria.id, categoria.nombre]));
  const opciones = opcionesCategoria(categorias, "gasto").filter((opcion) => !idsConPresupuesto.has(opcion.id));
  const viendoActual = mesConsultado === null;
  const monedaDisponible = !cargandoMoneda && !errorMoneda && monedaBase !== null;
  const puedeCrear = consulta && !consulta.error && monedaDisponible && !cargandoCategorias && !errorCategorias && opciones.length > 0;

  function volverAlMesActual() {
    setMesEntrada(mesActual);
    setMesConsultado(null);
    setErrorMes(null);
    setMensaje("");
  }

  function consultar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (!/^\d{4}-(0[1-9]|1[0-2])$/.test(mesEntrada) || mesEntrada > mesActual) {
      setErrorMes("Indica el mes actual o uno anterior (AAAA-MM).");
      return;
    }
    setErrorMes(null);
    setMesConsultado(mesEntrada === mesActual ? null : mesEntrada);
    setMensaje("");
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
            <CampoFormulario etiqueta="Consultar mes" htmlFor="presupuesto-mes" error={errorMes}>
              <input
                id="presupuesto-mes"
                type="month"
                max={mesActual}
                placeholder="AAAA-MM"
                value={mesEntrada}
                onChange={(e) => { setMesEntrada(e.target.value); setErrorMes(null); }}
              />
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
          <h2>{mostrarMes(mesConsultado ?? mesActual)}</h2>
          {!viendoActual && <span className="insignia insignia--neutra">Solo consulta</span>}
        </div>

        {mensaje && <p className="presupuesto-exito" role="status"><Icono nombre="check" tamano={16} />{mensaje}</p>}
        {!consulta && <p role="status" className="texto-explicativo">Cargando presupuestos…</p>}
        {consulta?.error && <MensajeError mensaje={consulta.error.mensaje} onReintentar={() => setIntento(intento + 1)} />}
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
