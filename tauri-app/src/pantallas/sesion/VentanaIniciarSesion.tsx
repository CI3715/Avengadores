// VentanaIniciarSesion.tsx — Pantalla "Iniciar sesión" (Entrega 5, RF-SOC-02): correo y contraseña.
// Envía con invoke('iniciar_sesion'): Rust llama a POST /sesiones y guarda el token en el llavero; aquí nunca se ve el token.
// Con credenciales incorrectas el servidor siempre responde "Correo o contraseña incorrectos." (exista o no el usuario).
// Sin conexión muestra un mensaje claro y el resto de la app sigue funcionando (RNF-17). Las validaciones las hace el servidor.
import { useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import Icono from "../../componentes/comunes/Icono";
import PestanasSesion from "./PestanasSesion";
import { useSesion } from "../../hooks/useSesion";
import { mensajeSinConexion } from "./mensajesSesion";
import type { ErrorApp } from "../../tipos/errores";
import "./sesion.css";

type Campo = "correo" | "contrasena";

const ID_FORMULARIO = "formulario-iniciar-sesion";

interface VentanaIniciarSesionProps {
  correoInicial?: string;     // correo ya escrito (ej. justo después de crear la cuenta)
  avisoExito?: string | null; // mensaje verde arriba (ej. "Usuario creado. Ahora puedes iniciar sesión.")
  onCerrar: () => void;
}

function VentanaIniciarSesion({ correoInicial = "", avisoExito = null, onCerrar }: VentanaIniciarSesionProps) {
  const { iniciarSesion } = useSesion();
  const [correo, setCorreo] = useState(correoInicial);
  const [contrasena, setContrasena] = useState("");
  const [errores, setErrores] = useState<Partial<Record<Campo, string>>>({});
  const [errorGeneral, setErrorGeneral] = useState<string | null>(null);
  const [enviando, setEnviando] = useState(false);

  function limpiarError(campo: Campo) {
    setErrores((actuales) => ({ ...actuales, [campo]: undefined }));
    setErrorGeneral(null);
  }

  async function enviar(evento: FormEvent) {
    evento.preventDefault();
    setErrores({});
    setErrorGeneral(null);
    setEnviando(true);
    try {
      await iniciarSesion({ correo: correo.trim(), contrasena });
      onCerrar();
    } catch (e) {
      const error = e as ErrorApp;
      if (error.campo === "correo" || error.campo === "contrasena") {
        setErrores({ [error.campo]: error.mensaje });
      } else if (error.campo === "servidor") {
        setErrorGeneral(mensajeSinConexion(error.mensaje));
      } else {
        // "Correo o contraseña incorrectos." y cualquier otro error general
        setErrorGeneral(error.mensaje);
      }
    } finally {
      setEnviando(false);
    }
  }

  const pie = (
    <>
      <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={enviando}>
        Cancelar
      </button>
      <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={enviando}>
        {enviando ? "Entrando…" : "Iniciar sesión"}
        {!enviando && <Icono nombre="siguiente" tamano={16} />}
      </button>
    </>
  );

  return (
    <Modal
      clase="modal--sesion"
      etiqueta="Cuentas Claras"
      titulo="Iniciar sesión"
      subtitulo="Iniciar sesión es opcional para tus finanzas personales. Lo necesitas para amigos y grupos."
      onCerrar={onCerrar}
      pie={pie}
      bloqueado={enviando}
    >
      <PestanasSesion activa="iniciar-sesion" deshabilitadas={enviando} />

      <form id={ID_FORMULARIO} className="formulario-sesion" onSubmit={enviar} noValidate>
        {avisoExito && (
          <p className="aviso-exito" role="status">
            <Icono nombre="escudo" tamano={16} />
            {avisoExito}
          </p>
        )}

        <CampoFormulario etiqueta="Correo electrónico" htmlFor="sesion-correo" error={errores.correo}>
          <input
            id="sesion-correo"
            type="email"
            autoComplete="email"
            placeholder="tucorreo@ejemplo.com"
            value={correo}
            onChange={(e) => {
              setCorreo(e.target.value);
              limpiarError("correo");
            }}
            disabled={enviando}
            autoFocus={!correoInicial}
          />
        </CampoFormulario>

        <CampoFormulario etiqueta="Contraseña" htmlFor="sesion-contrasena" error={errores.contrasena}>
          <input
            id="sesion-contrasena"
            type="password"
            autoComplete="current-password"
            placeholder="Mínimo 10 caracteres"
            value={contrasena}
            onChange={(e) => {
              setContrasena(e.target.value);
              limpiarError("contrasena");
            }}
            disabled={enviando}
            autoFocus={Boolean(correoInicial)}
          />
        </CampoFormulario>

        {/* Error general en rojo, justo encima de los botones */}
        {errorGeneral && (
          <p className="error-formulario" role="alert">
            {errorGeneral}
          </p>
        )}
      </form>
    </Modal>
  );
}

export default VentanaIniciarSesion
