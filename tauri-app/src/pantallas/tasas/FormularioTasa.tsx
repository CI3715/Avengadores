// FormularioTasa.tsx — Ventana "Nueva tasa" (RF-CAM-03): moneda de origen y de destino (con botón para intercambiarlas),
// valor ("1 USD = ___ VES"), fecha de la tasa (hoy por defecto) y fuente, con atajos para las fuentes más comunes.
// Las validaciones (monedas distintas, valor mayor que cero, fecha no futura, fuente obligatoria) las hace el núcleo;
// aquí solo se muestra debajo de cada campo el error que devuelva.
import { useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import { useMonedas } from "../../hooks/useMonedas";
import { entradaMontoParaNucleo, limpiarEntradaMonto } from "../../utilidades/entradaMonto";
import { fechaDeHoy } from "../../utilidades/fechas";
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

// Fuentes que se pueden elegir con un clic (el usuario también puede escribir otra)
const FUENTES_FRECUENTES = ["BCV", "Casa de cambio", "Estimación propia"];

const ID_FORMULARIO = "formulario-tasa";

interface FormularioTasaProps {
  origenInicial?: string;  // moneda de origen ya elegida al abrir (ej. desde el aviso de tasa faltante)
  destinoInicial?: string; // moneda de destino ya elegida al abrir
  onRegistrar: (payload: RegistrarTasaPayload) => Promise<unknown>; // guarda la tasa en el núcleo
  onCerrar: () => void;
}

function FormularioTasa({ origenInicial, destinoInicial, onRegistrar, onCerrar }: FormularioTasaProps) {
  const { monedas, cargando: cargandoMonedas, error: errorMonedas } = useMonedas();

  // Valores del formulario ("" = todavía no elegido por el usuario)
  const [origen, setOrigen] = useState(origenInicial ?? "");
  const [destino, setDestino] = useState(destinoInicial ?? "");
  const [valor, setValor] = useState(""); // texto tal como lo escribe el usuario, ej. "887,00"
  const [fecha, setFecha] = useState(fechaDeHoy());
  const [fuente, setFuente] = useState("");

  // Errores y estado del envío
  const [errores, setErrores] = useState<Partial<Record<Campo, string>>>({});
  const [errorGeneral, setErrorGeneral] = useState<string | null>(null);
  const [guardando, setGuardando] = useState(false);

  // Mientras el usuario no elija, se propone USD → VES (el catálogo viene en orden VES, USD, EUR, USDT).
  // El origen por defecto es la primera moneda distinta del destino, para no proponer un par como USD → USD.
  const destinoElegido = destino || monedas[0]?.codigo || "";
  const origenElegido = origen || monedas.find((m) => m.codigo !== destinoElegido)?.codigo || "";

  // Quita el error de un campo cuando el usuario lo modifica
  function limpiarError(campo: Campo) {
    setErrores((actuales) => ({ ...actuales, [campo]: undefined }));
    setErrorGeneral(null);
  }

  // Intercambia origen y destino (USD → VES pasa a ser VES → USD)
  function intercambiar() {
    setOrigen(destinoElegido);
    setDestino(origenElegido);
    limpiarError("origen");
    limpiarError("destino");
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
        fuente,
      });
      onCerrar();
    } catch (error) {
      mostrarError(error as ErrorApp);
    } finally {
      setGuardando(false);
    }
  }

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
      </button>
    </>
  );

  return (
    <Modal titulo="Nueva tasa" subtitulo="Se guarda solo en este dispositivo." onCerrar={onCerrar} pie={pie} bloqueado={guardando}>
      {/* noValidate: el navegador no valida nada, las reglas las revisa el núcleo */}
      <form id={ID_FORMULARIO} className="formulario-tasa" onSubmit={enviar} noValidate>
        {errorGeneral && <MensajeError mensaje={errorGeneral} />}
        {errorMonedas && <MensajeError mensaje={errorMonedas.mensaje} />}

        {/* Par de monedas: De ⇆ A */}
        <div className="tasa-par">
          <CampoFormulario etiqueta="De" htmlFor="tasa-origen" error={errores.origen}>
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

          <button
            type="button"
            className="tasa-intercambiar"
            onClick={intercambiar}
            disabled={guardando || cargandoMonedas}
            aria-label="Intercambiar monedas"
            title="Intercambiar monedas"
          >
            <Icono nombre="intercambiar" />
          </button>

          <CampoFormulario etiqueta="A" htmlFor="tasa-destino" error={errores.destino}>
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

        {/* Valor: "1 USD = ____ VES"; se limpia mientras se escribe (coma decimal) */}
        <CampoFormulario etiqueta="Valor" htmlFor="tasa-valor" error={errores.valor}>
          <div className="campo-monto">
            <span className="campo-monto-simbolo">1 {origenElegido} =</span>
            <input
              id="tasa-valor"
              type="text"
              inputMode="decimal"
              className="monto"
              placeholder="0"
              value={valor}
              onChange={(e) => {
                setValor(limpiarEntradaMonto(e.target.value));
                limpiarError("valor");
              }}
              disabled={guardando}
              autoFocus
            />
            <span className="campo-monto-simbolo">{destinoElegido}</span>
          </div>
        </CampoFormulario>

        {/* Fecha y fuente lado a lado (una debajo de la otra en pantallas angostas) */}
        <div className="tasa-fila">
          <CampoFormulario etiqueta="Fecha de la tasa" htmlFor="tasa-fecha" error={errores.fecha}>
            <input
              id="tasa-fecha"
              type="date"
              value={fecha}
              onChange={(e) => {
                setFecha(e.target.value);
                limpiarError("fecha");
              }}
              disabled={guardando}
            />
          </CampoFormulario>

          <CampoFormulario etiqueta="Fuente" htmlFor="tasa-fuente" error={errores.fuente}>
            <input
              id="tasa-fuente"
              type="text"
              placeholder="Ej.: BCV"
              value={fuente}
              onChange={(e) => {
                setFuente(e.target.value);
                limpiarError("fuente");
              }}
              disabled={guardando}
            />
            {/* Atajos: un clic escribe la fuente */}
            <div className="tasa-atajos">
              {FUENTES_FRECUENTES.map((opcion) => (
                <button
                  key={opcion}
                  type="button"
                  className={fuente === opcion ? "tasa-atajo tasa-atajo--elegido" : "tasa-atajo"}
                  onClick={() => {
                    setFuente(opcion);
                    limpiarError("fuente");
                  }}
                  disabled={guardando}
                >
                  {opcion}
                </button>
              ))}
            </div>
          </CampoFormulario>
        </div>
      </form>
    </Modal>
  );
}

export default FormularioTasa
