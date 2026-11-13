// PestanasSesion.tsx — Pestañas "Iniciar sesión | Crear cuenta" arriba de las dos ventanas de acceso, para pasar de una a la otra.
// Cada pestaña abre su propia ventana (son dos pantallas distintas, como pide la Entrega 5).
import { useSesion, type VentanaSesion } from "../../hooks/useSesion";

interface PestanasSesionProps {
  activa: Extract<VentanaSesion, "iniciar-sesion" | "crear-cuenta">;
  deshabilitadas?: boolean; // mientras se envía el formulario no se puede cambiar de pestaña
}

function PestanasSesion({ activa, deshabilitadas = false }: PestanasSesionProps) {
  const { abrirVentana } = useSesion();

  return (
    <div className="pestanas-sesion" role="tablist">
      <button
        type="button"
        role="tab"
        aria-selected={activa === "iniciar-sesion"}
        className={activa === "iniciar-sesion" ? "pestana-sesion pestana-sesion--activa" : "pestana-sesion"}
        onClick={() => abrirVentana("iniciar-sesion")}
        disabled={deshabilitadas}
      >
        Iniciar sesión
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={activa === "crear-cuenta"}
        className={activa === "crear-cuenta" ? "pestana-sesion pestana-sesion--activa" : "pestana-sesion"}
        onClick={() => abrirVentana("crear-cuenta")}
        disabled={deshabilitadas}
      >
        Crear cuenta
      </button>
    </div>
  );
}

export default PestanasSesion
