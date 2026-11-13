// Avatar.tsx — Círculo con las iniciales de una persona (ej. "AR"). Sin nombre muestra el ícono de usuario (usuario local, sin sesión).
// Se usa en el menú de usuario, en "Mi perfil" y en la pantalla Amigos.
import Icono from "./Icono";
import { iniciales } from "../../utilidades/iniciales";
import "./comunes.css";

interface AvatarProps {
  nombre?: string | null; // nombre visible; si falta, se dibuja el ícono de usuario
  tamano?: "chico" | "normal" | "grande";
}

function Avatar({ nombre, tamano = "normal" }: AvatarProps) {
  return (
    <span className={`avatar avatar--${tamano}`} aria-hidden="true">
      {nombre ? iniciales(nombre) : <Icono nombre="usuario" tamano={tamano === "grande" ? 26 : 18} />}
    </span>
  );
}

export default Avatar
