// VentanaCrearCuenta.tsx — Pantalla "Crear cuenta" (Entrega 5, RF-SOC-01): nombre de usuario, nombre visible, correo y contraseña.
// Envía con invoke('registrar_usuario'): Rust llama a POST /usuarios. Si un dato no es válido (400) o ya existe (409),
// el servidor indica el campo y aquí se muestra el mensaje debajo de ese campo (RNF-18). Las reglas las valida el servidor.
// Registrarse es opcional (RF-SOC-03) y ningún dato financiero viaja al servidor (INV-16).
import { useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import Icono from "../../componentes/comunes/Icono";
import PestanasSesion from "./PestanasSesion";
import { useSesion } from "../../hooks/useSesion";
import { mensajeSinConexion } from "./mensajesSesion";
import type { ErrorApp } from "../../tipos/errores";
import "./sesion.css";

type Campo = "nombre_de_usuario" | "nombre_visible" | "correo" | "contrasena";

const CAMPOS: Campo[] = ["nombre_de_usuario", "nombre_visible", "correo", "contrasena"];

const ID_FORMULARIO = "formulario-crear-cuenta";

interface VentanaCrearCuentaProps {
  onCreada: (correo: string) => void; // al crear la cuenta se pasa a "Iniciar sesión" con el correo ya escrito
  onCerrar: () => void;
}

function VentanaCrearCuenta({ onCreada, onCerrar }: VentanaCrearCuentaProps) {
  const { registrarse } = useSesion();
  const [valores, setValores] = useState<Record<Campo, string>>({
    nombre_de_usuario: "",
    nombre_visible: "",
    correo: "",
    contrasena: "",
  });
  const [errores, setErrores] = useState<Partial<Record<Campo, string>>>({});
  const [errorGeneral, setErrorGeneral] = useState<string | null>(null);
  const [enviando, setEnviando] = useState(false);

  // Guarda lo que se escribe en un campo y quita su error
  function cambiar(campo: Campo, valor: string) {
    setValores((actuales) => ({ ...actuales, [campo]: valor }));
    setErrores((actuales) => ({ ...actuales, [campo]: undefined }));
    setErrorGeneral(null);
  }

  async function enviar(evento: FormEvent) {
    evento.preventDefault();
    setErrores({});
    setErrorGeneral(null);
    setEnviando(true);
    try {
      const usuario = await registrarse({
        nombre_de_usuario: valores.nombre_de_usuario.trim(),
        nombre_visible: valores.nombre_visible.trim(),
        correo: valores.correo.trim(),
        contrasena: valores.contrasena,
      });
      onCreada(usuario.correo);
    } catch (e) {
      const error = e as ErrorApp;
      if (error.campo && (CAMPOS as string[]).includes(error.campo)) {
        setErrores({ [error.campo]: error.mensaje });
      } else if (error.campo === "servidor") {
        setErrorGeneral(mensajeSinConexion(error.mensaje));
      } else {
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
        {enviando ? "Creando…" : "Crear usuario"}
        {!enviando && <Icono nombre="siguiente" tamano={16} />}
      </button>
    </>
  );

  return (
    <Modal
      clase="modal--sesion"
      etiqueta="Cuentas Claras"
      titulo="Crear cuenta"
      subtitulo="Tu cuenta sirve para agregar amigos y compartir gastos. Tus finanzas personales siguen solo en este dispositivo."
      onCerrar={onCerrar}
      pie={pie}
      bloqueado={enviando}
    >
      <PestanasSesion activa="crear-cuenta" deshabilitadas={enviando} />

      <form id={ID_FORMULARIO} className="formulario-sesion" onSubmit={enviar} noValidate>
        <CampoFormulario
          etiqueta="Nombre de usuario"
          htmlFor="registro-usuario"
          error={errores.nombre_de_usuario}
          ayuda="De 3 a 30 caracteres: minúsculas, números, punto o guion bajo."
        >
          <input
            id="registro-usuario"
            type="text"
            autoComplete="username"
            placeholder="ej. usuario_nuevo"
            maxLength={30}
            value={valores.nombre_de_usuario}
            onChange={(e) => cambiar("nombre_de_usuario", e.target.value)}
            disabled={enviando}
            autoFocus
          />
        </CampoFormulario>

        <CampoFormulario
          etiqueta="Nombre visible"
          htmlFor="registro-nombre"
          error={errores.nombre_visible}
          ayuda="Es el nombre que verán tus amigos."
        >
          <input
            id="registro-nombre"
            type="text"
            autoComplete="name"
            placeholder="Tu nombre"
            value={valores.nombre_visible}
            onChange={(e) => cambiar("nombre_visible", e.target.value)}
            disabled={enviando}
          />
        </CampoFormulario>

        <CampoFormulario etiqueta="Correo" htmlFor="registro-correo" error={errores.correo}>
          <input
            id="registro-correo"
            type="email"
            autoComplete="email"
            placeholder="correo@ejemplo.com"
            value={valores.correo}
            onChange={(e) => cambiar("correo", e.target.value)}
            disabled={enviando}
          />
        </CampoFormulario>

        <CampoFormulario etiqueta="Contraseña" htmlFor="registro-contrasena" error={errores.contrasena}>
          <input
            id="registro-contrasena"
            type="password"
            autoComplete="new-password"
            placeholder="10 caracteres como mínimo"
            value={valores.contrasena}
            onChange={(e) => cambiar("contrasena", e.target.value)}
            disabled={enviando}
          />
        </CampoFormulario>

        {errorGeneral && (
          <p className="error-formulario" role="alert">
            {errorGeneral}
          </p>
        )}
      </form>
    </Modal>
  );
}

export default VentanaCrearCuenta
