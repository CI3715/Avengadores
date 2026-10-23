// FormularioNuevaCuenta.tsx — Ventana "Nueva cuenta": nombre, tipo, moneda (de useMonedas) y saldo inicial. Envía con onCrear y muestra en rojo el error que devuelva el núcleo, debajo del campo indicado o arriba si es general (RNF-18). Las validaciones las hace el dominio, no este componente. La moneda no se puede cambiar después (INV-18).
import { useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import SelectorTipoCuenta from "./SelectorTipoCuenta";
import { useMonedas } from "../../hooks/useMonedas";
import { entradaMontoParaNucleo, limpiarEntradaMonto } from "../../utilidades/entradaMonto";
import type { CrearCuentaPayload, TipoCuenta } from "../../tipos/cuenta";
import type { ErrorApp } from "../../tipos/errores";
import "./formularioNuevaCuenta.css";

// Campos del formulario que pueden mostrar un error (se llaman igual que en el núcleo)
type Campo = "nombre" | "tipo" | "moneda" | "saldo_inicial";
const CAMPOS: Campo[] = ["nombre", "tipo", "moneda", "saldo_inicial"];
// id del <form>; el botón "Crear cuenta" está en el pie del modal, fuera del form, y lo usa para enviarlo
const ID_FORMULARIO = "formulario-nueva-cuenta";

interface FormularioNuevaCuentaProps {
  onCrear: (payload: CrearCuentaPayload) => Promise<unknown>; // crea la cuenta en el núcleo
  onCerrar: () => void;                                       // cierra la ventana
}

function FormularioNuevaCuenta({ onCrear, onCerrar }: FormularioNuevaCuentaProps) {
  const { monedas, cargando: cargandoMonedas, error: errorMonedas } = useMonedas();

  // Valores del formulario
  const [nombre, setNombre] = useState("");
  const [tipo, setTipo] = useState<TipoCuenta>("efectivo");
  const [moneda, setMoneda] = useState("");
  const [saldo, setSaldo] = useState(""); // texto tal como lo escribe el usuario, ej. "1250,50"

  // Errores y estado del envío
  const [errores, setErrores] = useState<Partial<Record<Campo, string>>>({});
  const [errorGeneral, setErrorGeneral] = useState<string | null>(null);
  const [guardando, setGuardando] = useState(false);

  // Mientras el usuario no elija, se usa la primera moneda del catálogo.
  const monedaElegida = moneda || monedas[0]?.codigo || "";
  // Símbolo que se muestra delante del saldo inicial, ej. "$"
  const simbolo = monedas.find((m) => m.codigo === monedaElegida)?.simbolo ?? "";

  // Quita el error de un campo cuando el usuario lo modifica
  function limpiarError(campo: Campo) {
    setErrores((actuales) => ({ ...actuales, [campo]: undefined }));
    setErrorGeneral(null);
  }

  // Muestra el error del núcleo debajo del campo indicado, o arriba si es general
  function mostrarError(error: ErrorApp) {
    const campo = CAMPOS.find((c) => c === error.campo);
    if (campo) {
      setErrores({ [campo]: error.mensaje });
    } else {
      setErrorGeneral(error.mensaje);
    }
  }

  async function enviar(evento: FormEvent) {
    evento.preventDefault(); // evita que el navegador recargue la página al enviar
    setErrores({});
    setErrorGeneral(null);

    // 1. Pasar el saldo escrito ("1250,50") al formato del núcleo ("1250.50")
    const saldoInicial = entradaMontoParaNucleo(saldo);
    if (saldoInicial === null) {
      setErrores({ saldo_inicial: "Escribe un número válido, por ejemplo 1250,50." });
      return;
    }

    // 2. Enviar al núcleo; si acepta, se cierra la ventana y la lista se recarga
    setGuardando(true);
    try {
      await onCrear({ nombre, tipo, moneda: monedaElegida, saldo_inicial: saldoInicial });
      onCerrar();
    } catch (error) {
      mostrarError(error as ErrorApp);
    } finally {
      setGuardando(false);
    }
  }

  // Botones del pie del modal; "Crear cuenta" se desactiva si las monedas aún no cargan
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
        {guardando ? "Guardando…" : "Crear cuenta"}
      </button>
    </>
  );

  return (
    <Modal
      titulo="Nueva cuenta"
      subtitulo="Se guarda solo en este dispositivo."
      onCerrar={onCerrar}
      pie={pie}
      bloqueado={guardando}
    >
      {/* noValidate: el navegador no valida nada, las reglas las revisa el núcleo */}
      <form id={ID_FORMULARIO} className="formulario-cuenta" onSubmit={enviar} noValidate>
        {/* Errores generales arriba del formulario */}
        {errorGeneral && <MensajeError mensaje={errorGeneral} />}
        {errorMonedas && <MensajeError mensaje={errorMonedas.mensaje} />}

        <CampoFormulario etiqueta="Nombre" htmlFor="cuenta-nombre" error={errores.nombre}>
          <input
            id="cuenta-nombre"
            type="text"
            placeholder="Ej.: Cartera, Cuenta nómina"
            value={nombre}
            onChange={(e) => {
              setNombre(e.target.value);
              limpiarError("nombre");
            }}
            disabled={guardando}
            autoFocus
          />
        </CampoFormulario>

        <CampoFormulario etiqueta="Tipo de cuenta" error={errores.tipo}>
          <SelectorTipoCuenta
            valor={tipo}
            onCambiar={(nuevo) => {
              setTipo(nuevo);
              limpiarError("tipo");
            }}
            deshabilitado={guardando}
          />
        </CampoFormulario>

        {/* Moneda: catálogo del núcleo, con aviso de que no se puede cambiar después */}
        <CampoFormulario
          etiqueta="Moneda"
          htmlFor="cuenta-moneda"
          error={errores.moneda}
          ayuda="La moneda no se puede cambiar después de crear la cuenta."
        >
          <select
            id="cuenta-moneda"
            value={monedaElegida}
            onChange={(e) => {
              setMoneda(e.target.value);
              limpiarError("moneda");
            }}
            disabled={guardando || cargandoMonedas}
          >
            {cargandoMonedas && <option value="">Cargando monedas…</option>}
            {monedas.map((m) => (
              <option key={m.codigo} value={m.codigo}>
                {m.codigo} · {m.nombre} ({m.simbolo})
              </option>
            ))}
          </select>
        </CampoFormulario>

        {/* Saldo inicial con el símbolo de la moneda delante; se limpia mientras se escribe */}
        <CampoFormulario etiqueta="Saldo inicial" htmlFor="cuenta-saldo" error={errores.saldo_inicial}>
          <div className="campo-monto">
            <span className="campo-monto-simbolo">{simbolo}</span>
            <input
              id="cuenta-saldo"
              type="text"
              inputMode="decimal"
              className="monto"
              placeholder="0,00"
              value={saldo}
              onChange={(e) => {
                setSaldo(limpiarEntradaMonto(e.target.value));
                limpiarError("saldo_inicial");
              }}
              disabled={guardando}
            />
          </div>
        </CampoFormulario>
      </form>
    </Modal>
  );
}

export default FormularioNuevaCuenta
