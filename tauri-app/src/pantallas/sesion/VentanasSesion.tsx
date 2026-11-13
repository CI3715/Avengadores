// VentanasSesion.tsx — Muestra la ventana de sesión que esté abierta en useSesion: "Iniciar sesión", "Crear cuenta" o "Mi perfil".
// Va una sola vez en App, así cualquier parte de la app (menú de usuario, aviso de sesión vencida, Amigos…) puede abrirlas.
// Después de crear la cuenta pasa a "Iniciar sesión" con el correo ya escrito y un aviso verde.
import { useState } from "react";
import VentanaIniciarSesion from "./VentanaIniciarSesion";
import VentanaCrearCuenta from "./VentanaCrearCuenta";
import VentanaPerfil from "./VentanaPerfil";
import { useSesion } from "../../hooks/useSesion";

function VentanasSesion() {
  const { ventana, abrirVentana, cerrarVentana } = useSesion();
  // Correo de la cuenta recién creada (para escribirlo solo en "Iniciar sesión")
  const [correoNuevo, setCorreoNuevo] = useState<string | null>(null);

  function cerrar() {
    setCorreoNuevo(null);
    cerrarVentana();
  }

  if (ventana === "iniciar-sesion") {
    return (
      <VentanaIniciarSesion
        key={correoNuevo ?? "inicio"}
        correoInicial={correoNuevo ?? ""}
        avisoExito={correoNuevo ? "Usuario creado. Ahora puedes iniciar sesión." : null}
        onCerrar={cerrar}
      />
    );
  }

  if (ventana === "crear-cuenta") {
    return (
      <VentanaCrearCuenta
        onCreada={(correo) => {
          setCorreoNuevo(correo);
          abrirVentana("iniciar-sesion");
        }}
        onCerrar={cerrar}
      />
    );
  }

  if (ventana === "perfil") {
    return <VentanaPerfil onCerrar={cerrar} />;
  }

  return null;
}

export default VentanasSesion
