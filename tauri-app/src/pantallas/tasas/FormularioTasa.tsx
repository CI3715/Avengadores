// FormularioTasa.tsx — Ventana "Registrar tasa de cambio" (RF-CAM-03): moneda de origen y de destino lado a lado,
// cuánto vale 1 unidad de la de origen en la de destino, fecha de la tasa (hoy por defecto) y fuente.
// La fuente se elige de un desplegable (BCV, Estimación propia, Casa de cambio y las ya usadas) o se agrega una nueva,
// así no quedan dos fuentes iguales escritas distinto.
// Las validaciones (monedas distintas, valor mayor que cero, fecha no futura, fuente obligatoria) las hace el núcleo;
// aquí solo se muestra debajo de cada campo el error que devuelva.
import { useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import FormularioNuevaFuente from "./FormularioNuevaFuente";
import { useMonedas } from "../../hooks/useMonedas";
import { useFuentes } from "../../hooks/useFuentes";
import { useFechaContable } from "../../hooks/useFechaContable";
import { claveFuente } from "../../utilidades/fuentes";
import { entradaMontoParaNucleo, limpiarEntradaMonto } from "../../utilidades/entradaMonto";
import type { RegistrarTasaPayload } from "../../tipos/tasa";
import type { ErrorApp } from "../../tipos/errores";
import "./formularioTasa.css";

// Campos del formulario que pueden mostrar un error
type Campo = "origen" | "destino" | "valor" | "fecha" | "fuente";

// El núcleo nombra los campos a su manera; aquí se traducen a los campos del formulario
const CAMPO_SEGUN_NUCLEO: Record<string, Campo> = {
  moneda_origen: "origen",
  moneda_destino: "destino",
  valor: "valor",
  fecha: "fecha",
  fuente: "fuente",
};

const ID_FORMULARIO = "formulario-tasa";

// Valor especial del desplegable "Fuente" que abre el mini formulario "Agregar fuente"
const OPCION_AGREGAR = "__agregar_fuente__";

interface FormularioTasaProps {
  origenInicial?: string;  // moneda de origen ya elegida al abrir (ej. desde el aviso de tasa faltante)
  destinoInicial?: string; // moneda de destino ya elegida al abrir
  fuenteInicial?: string;  // fuente ya escrita al abrir (ej. desde el historial de "BCV")
  onRegistrar: (payload: RegistrarTasaPayload) => Promise<unknown>; // guarda la tasa en el núcleo
  onCerrar: () => void;
}

function FormularioTasa({ origenInicial, destinoInicial, fuenteInicial, onRegistrar, onCerrar }: FormularioTasaProps) {
  const { monedas, cargando: cargandoMonedas, error: errorMonedas } = useMonedas();
  const { fuentes, agregarFuente } = useFuentes();
  // true mientras se muestra el mini formulario "Agregar fuente"
  const [agregandoFuente, setAgregandoFuente] = useState(false);

  const { fechaContable } = useFechaContable();
  // Valores del formulario ("" = todavía no elegido por el usuario)
  const [origen, setOrigen] = useState(origenInicial ?? "");
  const [destino, setDestino] = useState(destinoInicial ?? "");
  const [valor, setValor] = useState(""); // texto tal como lo escribe el usuario, ej. "887,00"
  const [fechaEditada, setFechaEditada] = useState<string | null>(null);
  const fecha = fechaEditada ?? fechaContable;
  const [fuente, setFuente] = useState(fuenteInicial ?? "");

  // Errores y estado del envío
  const [errores, setErrores] = useState<Partial<Record<Campo, string>>>({});
  const [errorGeneral, setErrorGeneral] = useState<string | null>(null);
  const [guardando, setGuardando] = useState(false);

  // Mientras el usuario no elija, se propone USD → VES: el destino es la primera moneda del catálogo (VES)
  // y el origen la primera distinta del destino, para no proponer un par como VES → VES.
  const destinoElegido = destino || monedas[0]?.codigo || "";
  const origenElegido = origen || monedas.find((m) => m.codigo !== destinoElegido)?.codigo || "";

  // Quita el error de un campo cuando el usuario lo modifica
  function limpiarError(campo: Campo) {
    setErrores((actuales) => ({ ...actuales, [campo]: undefined }));
    setErrorGeneral(null);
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

    // 1. Pasar el valor escrito ("887,00") al formato del núcleo ("887.00")
    const valorNucleo = entradaMontoParaNucleo(valor);
    if (valorNucleo === null) {
      setErrores({ valor: "Escribe un número válido, por ejemplo 887,00." });
      return;
    }

    // 2. Sin fecha no se puede armar la tasa (el calendario puede quedar vacío si se borra)
    if (fecha === "") {
      setErrores({ fecha: "Elige el día al que corresponde la tasa." });
      return;
    }

    // 3. Enviar al núcleo; si acepta, se cierra la ventana y la lista se recarga
    setGuardando(true);
    try {
      await onRegistrar({
        moneda_origen: origenElegido,
        moneda_destino: destinoElegido,
        valor: valorNucleo,
        fecha,
        fuente: fuenteElegida,
      });
      onCerrar();
    } catch (error) {
      mostrarError(error as ErrorApp);
    } finally {
      setGuardando(false);
    }
  }

  // Fuente elegida tal como aparece en la lista (ej. si llega "bcv" se marca "BCV")
  const fuenteElegida = fuentes.find((f) => claveFuente(f) === claveFuente(fuente)) ?? fuente;
  // Opciones de fuente. Si la elegida (ej. al abrir desde el historial) todavía no está en la lista, se suma
  const opcionesFuente = fuenteElegida === "" || fuentes.includes(fuenteElegida) ? fuentes : [...fuentes, fuenteElegida];

  // Opciones de los selectores de moneda: "USD · Dólar estadounidense"
  const opcionesMoneda = monedas.map((m) => (
    <option key={m.codigo} value={m.codigo}>
      {m.codigo} · {m.nombre}
    </option>
  ));

  const pie = (
    <>
      <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={guardando}>
        Cancelar
      </button>
      <button
        type="submit"
        form={ID_FORMULARIO}
        className="boton boton--primario"
        disabled={guardando || cargandoMonedas || monedas.length === 0}
      >
        {guardando ? "Guardando…" : "Guardar tasa"}
        {!guardando && <Icono nombre="siguiente" tamano={16} />}
      </button>
    </>
  );

  return (
    <Modal
      etiqueta="Divisas locales"
      titulo="Registrar tasa de cambio"
      subtitulo="Una tasa explícita, con fecha y fuente. No hay conversiones automáticas."
      onCerrar={onCerrar}
      pie={pie}
      bloqueado={guardando}
    >
      {/* noValidate: el navegador no valida nada, las reglas las revisa el núcleo */}
      <form id={ID_FORMULARIO} className="formulario-tasa" onSubmit={enviar} noValidate>
        {errorGeneral && <MensajeError mensaje={errorGeneral} />}
        {errorMonedas && <MensajeError mensaje={errorMonedas.mensaje} />}

        {/* Moneda origen y moneda destino lado a lado */}
        <div className="formulario-fila">
          <CampoFormulario etiqueta="Moneda origen" htmlFor="tasa-origen" error={errores.origen}>
            <select
              id="tasa-origen"
              value={origenElegido}
              onChange={(e) => {
                setOrigen(e.target.value);
                limpiarError("origen");
              }}
              disabled={guardando || cargandoMonedas}
            >
              {opcionesMoneda}
            </select>
          </CampoFormulario>

          <CampoFormulario etiqueta="Moneda destino" htmlFor="tasa-destino" error={errores.destino}>
            <select
              id="tasa-destino"
              value={destinoElegido}
              onChange={(e) => {
                setDestino(e.target.value);
                limpiarError("destino");
              }}
              disabled={guardando || cargandoMonedas}
            >
              {opcionesMoneda}
            </select>
          </CampoFormulario>
        </div>

        {/* Valor: cuántas unidades de destino vale 1 de origen; se limpia mientras se escribe (coma decimal) */}
        <CampoFormulario
          etiqueta="1 unidad equivale a"
          htmlFor="tasa-valor"
          error={errores.valor}
          ayuda={`Cuántos ${destinoElegido} vale 1 ${origenElegido}. Se permiten hasta 8 decimales.`}
        >
          <input
            id="tasa-valor"
            type="text"
            inputMode="decimal"
            className="monto"
            placeholder="Ej. 887,00"
            value={valor}
            onChange={(e) => {
              setValor(limpiarEntradaMonto(e.target.value));
              limpiarError("valor");
            }}
            disabled={guardando}
            autoFocus
          />
        </CampoFormulario>

        {/* Fecha y fuente lado a lado (una debajo de la otra en pantallas angostas) */}
        <div className="formulario-fila">
          <CampoFormulario etiqueta="Fecha" htmlFor="tasa-fecha" error={errores.fecha}>
            <input
              id="tasa-fecha"
              type="date"
              value={fecha}
              onChange={(e) => {
                setFechaEditada(e.target.value);
                limpiarError("fecha");
              }}
              disabled={guardando}
            />
          </CampoFormulario>

          {/* Fuente: desplegable con las de fábrica, las ya usadas y la opción "Agregar fuente" al final */}
          <CampoFormulario etiqueta="Fuente" htmlFor="tasa-fuente" error={errores.fuente}>
            <select
              id="tasa-fuente"
              value={fuenteElegida}
              onChange={(e) => {
                if (e.target.value === OPCION_AGREGAR) {
                  setAgregandoFuente(true);
                } else {
                  setFuente(e.target.value);
                  limpiarError("fuente");
                }
              }}
              disabled={guardando}
            >
              <option value="" disabled>
                Elige una fuente
              </option>
              {opcionesFuente.map((f) => (
                <option key={f} value={f}>
                  {f}
                </option>
              ))}
              <option value={OPCION_AGREGAR}>+ Agregar fuente…</option>
            </select>
          </CampoFormulario>
        </div>

        {/* Mini formulario para agregar una fuente nueva; al agregarla queda elegida */}
        {agregandoFuente && (
          <FormularioNuevaFuente
            onAgregar={(nombre) => {
              setFuente(agregarFuente(nombre));
              setAgregandoFuente(false);
              limpiarError("fuente");
            }}
            onCancelar={() => setAgregandoFuente(false)}
          />
        )}
      </form>
    </Modal>
  );
}

export default FormularioTasa
