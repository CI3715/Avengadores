// AccesoCompartido.tsx — Vista centrada para las pantallas compartidas (Amigos, Grupos) cuando no se pueden usar:
//  - "sin-sesion": invita a iniciar sesión (Entrega 6: "Sin sesión, estas pantallas invitan a iniciar sesión")
//  - "vencida":    la sesión venció; invita a entrar de nuevo
//  - "sin-conexion": el servidor no responde y no hay copia guardada; lo personal sigue funcionando (RNF-17)
import Icono from "./Icono";
import "./comunes.css";

interface AccesoCompartidoProps {
  tipo: "sin-sesion" | "vencida" | "sin-conexion";
  titulo: string;      // para "sin-sesion"; en "sin-conexion" reemplaza el texto de siempre si no está vacío
  descripcion: string; // igual que titulo ("vencida" siempre usa su propio texto)
  onIniciarSesion: () => void;
  onReintentar: () => void;
  onIrAMisCuentas: () => void;
}

function AccesoCompartido({ tipo, titulo, descripcion, onIniciarSesion, onReintentar, onIrAMisCuentas }: AccesoCompartidoProps) {
  if (tipo === "sin-conexion") {
    return (
      <section className="acceso-compartido">
        <div className="acceso-arte acceso-arte--sin-conexion">
          <Icono nombre="sin-conexion" tamano={33} />
        </div>
        <h2>{titulo || "Sin conexión al servicio"}</h2>
        <p>
          {descripcion ||
            "Amigos y grupos necesitan estar conectados. Puedes seguir usando tus cuentas, movimientos y tasas con normalidad."}
        </p>
        <div className="acceso-acciones">
          <button type="button" className="boton boton--primario" onClick={onIrAMisCuentas}>
            Ir a mis cuentas
            <Icono nombre="siguiente" tamano={16} />
          </button>
          <button type="button" className="boton boton--secundario" onClick={onReintentar}>
            <Icono nombre="recargar" tamano={16} />
            Reintentar
          </button>
        </div>
        <p className="acceso-nota">Cuando el servidor vuelva a responder, toca «Reintentar».</p>
      </section>
    );
  }

  const vencida = tipo === "vencida";
  return (
    <section className="acceso-compartido">
      <div className="acceso-arte">
        <Icono nombre="candado" tamano={33} />
      </div>
      <h2>{vencida ? "Tu sesión venció" : titulo}</h2>
      <p>
        {vencida
          ? "Inicia sesión de nuevo para usar amigos y grupos. Tus cuentas personales permanecen disponibles."
          : descripcion}
      </p>
      <div className="acceso-acciones">
        <button type="button" className="boton boton--primario" onClick={onIniciarSesion}>
          <Icono nombre="candado" tamano={17} />
          Iniciar sesión
        </button>
      </div>
      <p className="acceso-nota">Tu registro personal sigue completamente disponible sin una cuenta.</p>
    </section>
  );
}

export default AccesoCompartido
