// FormularioMoneda.tsx — Ventana "Crear moneda" (RF-CAM-01, monedas propias): código, símbolo, nombre y número de decimales.
// Las reglas (código de 3 a 5 letras mayúsculas y único, nombre y símbolo obligatorios, decimales de 0 a 8) las valida el núcleo;
// aquí solo se muestra debajo de cada campo el error que devuelva. Las monedas de fábrica no se pueden editar ni eliminar.
import { useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import type { CrearMonedaPayload } from "../../tipos/moneda";
import type { ErrorApp } from "../../tipos/errores";
import "./formularioTasa.css";

// Campos del formulario que pueden mostrar un error (se llaman igual que en el núcleo)
type Campo = "codigo" | "simbolo" | "nombre" | "decimales";
const CAMPOS: Campo[] = ["codigo", "simbolo", "nombre", "decimales"];

// Opciones del selector de decimales: de 0 a 8
const OPCIONES_DECIMALES = [0, 1, 2, 3, 4, 5, 6, 7, 8];

const ID_FORMULARIO = "formulario-moneda";

interface FormularioMonedaProps {
  onCrear: (payload: CrearMonedaPayload) => Promise<unknown>; // guarda la moneda en el núcleo
  onCerrar: () => void;
}

function FormularioMoneda({ onCrear, onCerrar }: FormularioMonedaProps) {
  // Valores del formulario
  const [codigo, setCodigo] = useState("");
  const [simbolo, setSimbolo] = useState("");
  const [nombre, setNombre] = useState("");
  const [decimales, setDecimales] = useState(2);

  // Errores y estado del envío
  const [errores, setErrores] = useState<Partial<Record<Campo, string>>>({});
  const [errorGeneral, setErrorGeneral] = useState<string | null>(null);
  const [guardando, setGuardando] = useState(false);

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
    evento.preventDefault();
    setErrores({});
    setErrorGeneral(null);

    // Se envía tal cual al núcleo; si acepta, se cierra la ventana y el catálogo se recarga
    setGuardando(true);
    try {
      await onCrear({ codigo, simbolo, nombre, decimales });
      onCerrar();
    } catch (error) {
      mostrarError(error as ErrorApp);
    } finally {
      setGuardando(false);
    }
  }

  const pie = (
    <>
      <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={guardando}>
        Cancelar
      </button>
      <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={guardando}>
        {guardando ? "Guardando…" : "Guardar moneda"}
        {!guardando && <Icono nombre="siguiente" tamano={16} />}
      </button>
    </>
  );

  return (
    <Modal
      etiqueta="Catálogo personal"
      titulo="Crear moneda"
      subtitulo="Los códigos de fábrica no se pueden editar ni eliminar."
      onCerrar={onCerrar}
      pie={pie}
      bloqueado={guardando}
    >
      {/* noValidate: el navegador no valida nada, las reglas las revisa el núcleo */}
      <form id={ID_FORMULARIO} className="formulario-moneda" onSubmit={enviar} noValidate>
        {errorGeneral && <MensajeError mensaje={errorGeneral} />}

        {/* Código y símbolo lado a lado */}
        <div className="formulario-fila">
          <CampoFormulario etiqueta="Código (3–5 letras)" htmlFor="moneda-codigo" error={errores.codigo}>
            <input
              id="moneda-codigo"
              type="text"
              placeholder="ABC"
              maxLength={5}
              value={codigo}
              onChange={(e) => {
                // Se pasa a mayúsculas mientras se escribe, solo para comodidad del usuario
                setCodigo(e.target.value.toUpperCase());
                limpiarError("codigo");
              }}
              disabled={guardando}
              autoFocus
            />
          </CampoFormulario>

          <CampoFormulario etiqueta="Símbolo" htmlFor="moneda-simbolo" error={errores.simbolo}>
            <input
              id="moneda-simbolo"
              type="text"
              placeholder="¤"
              value={simbolo}
              onChange={(e) => {
                setSimbolo(e.target.value);
                limpiarError("simbolo");
              }}
              disabled={guardando}
            />
          </CampoFormulario>
        </div>

        <CampoFormulario etiqueta="Nombre" htmlFor="moneda-nombre" error={errores.nombre}>
          <input
            id="moneda-nombre"
            type="text"
            placeholder="Moneda personal"
            value={nombre}
            onChange={(e) => {
              setNombre(e.target.value);
              limpiarError("nombre");
            }}
            disabled={guardando}
          />
        </CampoFormulario>

        <CampoFormulario etiqueta="Decimales" htmlFor="moneda-decimales" error={errores.decimales}>
          <select
            id="moneda-decimales"
            value={decimales}
            onChange={(e) => {
              setDecimales(Number(e.target.value));
              limpiarError("decimales");
            }}
            disabled={guardando}
          >
            {OPCIONES_DECIMALES.map((n) => (
              <option key={n} value={n}>
                {n}
              </option>
            ))}
          </select>
        </CampoFormulario>
      </form>
    </Modal>
  );
}

export default FormularioMoneda
