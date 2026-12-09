// FormularioMovimiento.tsx — Ventana para registrar un gasto o un ingreso en una cuenta (Entrega 3): tipo, monto, fecha, categoría y nota opcional.
// Desde el detalle de una cuenta, la cuenta ya está elegida. Desde "Mis cuentas" aparece primero el campo "Cuenta" para elegirla.
// La moneda es siempre la de la cuenta; el usuario no la elige.
// Las validaciones (monto positivo, decimales, categoría, fecha) las hace el núcleo; aquí solo se muestra el error que devuelva.
// Antes de un gasto que deja la cuenta en negativo se pide confirmación (RF-LIB-04).
// La categoría se elige entre las del mismo tipo que el movimiento (gasto o ingreso), porque el núcleo rechaza las del otro tipo.
// Desde aquí también se puede crear una categoría nueva (del mismo tipo), que queda seleccionada al crearla.
import { useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import SelectorTipoMovimiento from "./SelectorTipoMovimiento";
import FormularioNuevaCategoria from "../categorias/FormularioNuevaCategoria";
import { opcionesCategoria } from "../categorias/opcionesCategoria";
import { useCategorias } from "../../hooks/useCategorias";
import { useVersionLibro } from "../../hooks/useCambiosLibro";
import { useFechaContable } from "../../hooks/useFechaContable";
import { useSugerenciaCategoria } from "../../hooks/useSugerenciaCategoria";
import { entradaMontoParaNucleo, limpiarEntradaMonto } from "../../utilidades/entradaMonto";
import { gastoDejaSaldoNegativo } from "../../utilidades/compararMontos";
import type { CuentaDto, DetalleCuentaDto } from "../../tipos/cuenta";
import type { TipoCategoria } from "../../tipos/categoria";
import type { MovimientoDetalleDto, RegistrarMovimientoPayload, TipoMovimiento } from "../../tipos/movimiento";
import type { ErrorApp } from "../../tipos/errores";
import "./formularioMovimiento.css";

// Campos del formulario que pueden mostrar un error
type Campo = "cuenta" | "tipo" | "monto" | "fecha" | "categoria" | "nota";

// El núcleo nombra los campos a su manera; aquí se traducen a los campos del formulario
const CAMPO_SEGUN_NUCLEO: Record<string, Campo> = {
  cuenta_id: "cuenta",
  tipo_movimiento: "tipo",
  monto: "monto",
  fecha: "fecha",
  categoria: "categoria",
  categoria_id: "categoria",
  descripcion: "nota",
};

const ID_FORMULARIO = "formulario-movimiento";

// Lo que el formulario necesita de la cuenta, venga del detalle de la cuenta o de la lista de "Mis cuentas"
interface CuentaDelMovimiento {
  id: string;
  nombre: string;
  moneda: string;
  simbolo: string;
  saldoActual: string;     // texto decimal del núcleo, solo para avisar si un gasto deja la cuenta en negativo
  saldoFormateado: string; // saldo tal como lo formatea el núcleo, ej. "$ 120,00"
}

function desdeDetalle(cuenta: DetalleCuentaDto): CuentaDelMovimiento {
  return {
    id: cuenta.cuenta_id,
    nombre: cuenta.nombre,
    moneda: cuenta.moneda,
    simbolo: cuenta.simbolo_moneda,
    saldoActual: cuenta.saldo_actual,
    saldoFormateado: cuenta.saldo_actual_formateado,
  };
}

function desdeLista(cuenta: CuentaDto): CuentaDelMovimiento {
  return {
    id: cuenta.id,
    nombre: cuenta.nombre,
    moneda: cuenta.moneda,
    simbolo: cuenta.simbolo_moneda,
    saldoActual: cuenta.saldo_actual,
    saldoFormateado: cuenta.saldo_formateado,
  };
}

// Se pasa una de las dos: `cuenta` (desde el detalle, ya elegida) o `cuentas` (desde Mis cuentas, se elige en el formulario)
interface FormularioMovimientoProps {
  cuenta?: DetalleCuentaDto; // cuenta donde se anota el movimiento; no se muestra el campo "Cuenta"
  cuentas?: CuentaDto[];     // cuentas para elegir en el campo "Cuenta"
  onRegistrar: (payload: RegistrarMovimientoPayload) => Promise<MovimientoDetalleDto>;
  onRegistrado: (movimiento: MovimientoDetalleDto) => void;
  onCerrar: () => void;
}

function FormularioMovimiento({ cuenta, cuentas, onRegistrar, onRegistrado, onCerrar }: FormularioMovimientoProps) {
  const { categorias, cargando: cargandoCategorias, error: errorCategorias, crearCategoria } = useCategorias();
  // true mientras se muestra el mini formulario "Nueva categoría"
  const [creandoCategoria, setCreandoCategoria] = useState(false);

  // Cuentas posibles: la del detalle, o todas las de Mis cuentas (entonces se muestra el campo "Cuenta")
  const eligeCuenta = cuentas !== undefined;
  const opcionesCuenta = cuentas ? cuentas.map(desdeLista) : cuenta ? [desdeDetalle(cuenta)] : [];
  const [cuentaId, setCuentaId] = useState(opcionesCuenta[0]?.id ?? "");
  // Cuenta elegida (si la elegida ya no está, se usa la primera)
  const cuentaElegida = opcionesCuenta.find((c) => c.id === cuentaId) ?? opcionesCuenta[0];

  // Valores del formulario
  const { fechaContable } = useFechaContable();
  const [tipo, setTipo] = useState<TipoMovimiento>("Gasto");
  const [monto, setMonto] = useState("");
  const [fechaEditada, setFechaEditada] = useState<string | null>(null);
  const fecha = fechaEditada ?? fechaContable;
  const [categoriaManualId, setCategoriaManualId] = useState<string | null>(null);
  const [nota, setNota] = useState("");

  const tipoCategoria: TipoCategoria = tipo === "Gasto" ? "gasto" : "ingreso";
  const opciones = opcionesCategoria(categorias, tipoCategoria);
  const versionLibro = useVersionLibro("personal");
  const { sugerencia, cargando: buscandoSugerencia } = useSugerenciaCategoria({
    texto: nota,
    habilitada: tipo === "Gasto",
    versionLibro,
  });
  const sugerida = sugerencia && opciones.find((opcion) => opcion.id === (sugerencia.subcategoriaId ?? sugerencia.categoriaId));
  const candidataId = categoriaManualId ?? sugerida?.id ?? "";
  const categoriaElegida = opciones.some((opcion) => opcion.id === candidataId) ? candidataId : "";

  // Errores y estado del envío
  const [errores, setErrores] = useState<Partial<Record<Campo, string>>>({});
  const [errorGeneral, setErrorGeneral] = useState<string | null>(null);
  const [guardando, setGuardando] = useState(false);
  // true cuando se está mostrando la advertencia de saldo negativo y se espera la confirmación
  const [confirmandoNegativo, setConfirmandoNegativo] = useState(false);

  // Quita el error de un campo cuando el usuario lo modifica
  function limpiarError(campo: Campo) {
    setErrores((actuales) => ({ ...actuales, [campo]: undefined }));
    setErrorGeneral(null);
    // Si cambia la cuenta, el monto o el tipo, la advertencia anterior ya no aplica
    if (campo === "cuenta" || campo === "monto" || campo === "tipo") setConfirmandoNegativo(false);
  }

  // Muestra el error del núcleo debajo del campo indicado, o arriba si es general
  function mostrarError(error: ErrorApp) {
    const campo = error.campo ? CAMPO_SEGUN_NUCLEO[error.campo] : undefined;
    if (campo) {
      setErrores({ [campo]: error.mensaje });
    } else {
      setErrorGeneral(error.mensaje);
    }
  }

  async function enviar(evento: FormEvent) {
    evento.preventDefault();
    setErrores({});
    setErrorGeneral(null);
    if (guardando || !cuentaElegida) return;

    // 1. Pasar el monto escrito ("50,00") al formato del núcleo ("50.00")
    const montoNucleo = entradaMontoParaNucleo(monto);
    if (montoNucleo === null) {
      setErrores({ monto: "Escribe un número válido, por ejemplo 50,00." });
      return;
    }

    // 2. Si es un gasto que deja la cuenta en negativo, primero se pide confirmación
    if (tipo === "Gasto" && !confirmandoNegativo && gastoDejaSaldoNegativo(cuentaElegida.saldoActual, montoNucleo)) {
      setConfirmandoNegativo(true);
      return;
    }

    // 3. El registro y la actualización posterior de la pantalla son operaciones distintas.
    setGuardando(true);
    let movimiento: MovimientoDetalleDto;
    try {
      movimiento = await onRegistrar({
        cuenta_id: cuentaElegida.id,
        tipo_movimiento: tipo,
        monto: montoNucleo,
        moneda: cuentaElegida.moneda,
        categoria_id: categoriaElegida,
        descripcion: nota,
        fecha,
      });
    } catch (error) {
      setConfirmandoNegativo(false);
      mostrarError(error as ErrorApp);
      return;
    } finally {
      setGuardando(false);
    }
    onRegistrado(movimiento);
    onCerrar();
  }

  // Botones del pie: cambian cuando se está pidiendo confirmar el saldo negativo
  const pie = confirmandoNegativo ? (
    <>
      <button type="button" className="boton boton--secundario" onClick={() => setConfirmandoNegativo(false)} disabled={guardando}>
        Revisar
      </button>
      <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={guardando}>
        {guardando ? "Guardando…" : "Registrar de todas formas"}
      </button>
    </>
  ) : (
    <>
      <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={guardando}>
        Cancelar
      </button>
      <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={guardando || !cuentaElegida}>
        {guardando ? "Guardando…" : tipo === "Gasto" ? "Registrar gasto" : "Registrar ingreso"}
      </button>
    </>
  );

  return (
    <Modal
      titulo="Registrar movimiento"
      subtitulo={cuentaElegida ? `En ${cuentaElegida.nombre} · ${cuentaElegida.moneda}` : undefined}
      onCerrar={onCerrar}
      pie={pie}
      bloqueado={guardando}
    >
      <form id={ID_FORMULARIO} className="formulario-movimiento" onSubmit={enviar} noValidate>
        {errorGeneral && <MensajeError mensaje={errorGeneral} />}
        {errorCategorias && <MensajeError mensaje={errorCategorias.mensaje} />}

        {/* Solo desde "Mis cuentas": elegir en qué cuenta se anota ("Banco principal · USD") */}
        {eligeCuenta && (
          <CampoFormulario etiqueta="Cuenta" htmlFor="movimiento-cuenta" error={errores.cuenta}>
            <select
              id="movimiento-cuenta"
              value={cuentaElegida?.id ?? ""}
              onChange={(e) => {
                setCuentaId(e.target.value);
                limpiarError("cuenta");
              }}
              disabled={guardando}
            >
              {opcionesCuenta.map((opcion) => (
                <option key={opcion.id} value={opcion.id}>
                  {opcion.nombre} · {opcion.moneda}
                </option>
              ))}
            </select>
          </CampoFormulario>
        )}

        <CampoFormulario etiqueta="Tipo" error={errores.tipo}>
          <SelectorTipoMovimiento
            valor={tipo}
            onCambiar={(nuevo) => {
              if (nuevo !== tipo) {
                setCategoriaManualId(null);
                setCreandoCategoria(false);
              }
              setTipo(nuevo);
              limpiarError("tipo");
            }}
            deshabilitado={guardando}
          />
        </CampoFormulario>

        {/* Monto con el símbolo de la moneda de la cuenta delante */}
        <CampoFormulario etiqueta="Monto" htmlFor="movimiento-monto" error={errores.monto}>
          <div className="campo-monto">
            <span className="campo-monto-simbolo">{cuentaElegida?.simbolo}</span>
            <input
              id="movimiento-monto"
              type="text"
              inputMode="decimal"
              className="monto"
              placeholder="0,00"
              value={monto}
              onChange={(e) => {
                setMonto(limpiarEntradaMonto(e.target.value));
                limpiarError("monto");
              }}
              disabled={guardando}
              autoFocus
            />
          </div>
        </CampoFormulario>

        <CampoFormulario etiqueta="Fecha" htmlFor="movimiento-fecha" error={errores.fecha}>
          <input
            id="movimiento-fecha"
            type="date"
            value={fecha}
            onChange={(e) => {
              setFechaEditada(e.target.value);
              limpiarError("fecha");
            }}
            disabled={guardando}
          />
        </CampoFormulario>

        {/* Categoría: selector y, debajo, la opción de crear una nueva */}
        <div className="grupo-categoria">
          <CampoFormulario etiqueta="Categoría" htmlFor="movimiento-categoria" error={errores.categoria}>
            <select
              id="movimiento-categoria"
              value={categoriaElegida}
              onChange={(e) => {
                setCategoriaManualId(e.target.value);
                limpiarError("categoria");
              }}
              disabled={guardando || cargandoCategorias}
            >
              {/* Sin categoría elegida se envía vacía y el núcleo la rechaza indicando el campo */}
              <option value="">
                {cargandoCategorias ? "Cargando categorías…" : `Elige una categoría de ${tipoCategoria}`}
              </option>
              {opciones.map((opcion) => (
                <option key={opcion.id} value={opcion.id}>
                  {opcion.etiqueta}
                </option>
              ))}
            </select>
          </CampoFormulario>

          {buscandoSugerencia && <p className="campo-mensaje" role="status">Buscando sugerencia…</p>}
          {sugerida && sugerencia && (
            <p className="campo-mensaje" role="status">
              <span className="insignia insignia--base">Sugerida</span>
              <span><strong>{sugerida.etiqueta}</strong> · {sugerencia.motivo}</span>
            </p>
          )}

          {creandoCategoria ? (
            // Mini formulario: al crear, la categoría nueva queda elegida en el selector
            <FormularioNuevaCategoria
              tipo={tipoCategoria}
              onCrear={crearCategoria}
              onCreada={(categoria) => {
                setCategoriaManualId(categoria.id);
                limpiarError("categoria");
                setCreandoCategoria(false);
              }}
              onCancelar={() => setCreandoCategoria(false)}
            />
          ) : (
            <button
              type="button"
              className="boton-nueva-categoria"
              onClick={() => setCreandoCategoria(true)}
              disabled={guardando}
            >
              <Icono nombre="mas" tamano={14} />
              Nueva categoría
            </button>
          )}
        </div>

        <CampoFormulario etiqueta="Nota (opcional)" htmlFor="movimiento-nota" error={errores.nota}>
          <input
            id="movimiento-nota"
            type="text"
            placeholder="Ej.: Mercado del sábado"
            value={nota}
            onChange={(e) => {
              setNota(e.target.value);
              limpiarError("nota");
            }}
            disabled={guardando}
          />
        </CampoFormulario>

        {/* Advertencia de saldo negativo: aparece antes de confirmar el gasto */}
        {confirmandoNegativo && (
          <div className="advertencia" role="alert">
            <Icono nombre="alerta" />
            <p>
              Este gasto dejará la cuenta con saldo negativo. Saldo actual:{" "}
              <strong className="monto">{cuentaElegida?.saldoFormateado}</strong>. ¿Quieres registrarlo de todas formas?
            </p>
          </div>
        )}
      </form>
    </Modal>
  );
}

export default FormularioMovimiento
