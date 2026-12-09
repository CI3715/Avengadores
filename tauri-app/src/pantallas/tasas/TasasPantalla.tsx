// TasasPantalla.tsx — Pantalla "Monedas y tasas" (Entrega 4: RF-CAM-01, RF-CAM-03, RF-CAM-06).
// Arriba, "Tasas registradas": una fila por cada fuente y par con su tasa vigente; al tocarla se abre su historial.
// Abajo, "Catálogo de monedas": monedas de fábrica y propias, la marca de la moneda base y el botón "Añadir moneda".
// Las tasas cuya tasa usó el núcleo en el patrimonio de hoy llevan la marca "Usada en tu patrimonio".
import { useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import MensajeError from "../../componentes/comunes/MensajeError";
import TablaTasas from "./TablaTasas";
import CatalogoMonedas from "./CatalogoMonedas";
import FormularioTasa from "./FormularioTasa";
import FormularioMoneda from "./FormularioMoneda";
import { useTasas } from "../../hooks/useTasas";
import { useMonedas } from "../../hooks/useMonedas";
import { useMonedaBase } from "../../hooks/useMonedaBase";
import { usePatrimonio } from "../../hooks/usePatrimonio";
import { useFechaContable } from "../../hooks/useFechaContable";
import type { GrupoTasas } from "./gruposTasa";
import "./tasas.css";

interface TasasPantallaProps {
  onAbrirGrupo: (grupo: GrupoTasas) => void; // abre el historial de una fuente y par (ej. "BCV · USD → VES")
}

function TasasPantalla({ onAbrirGrupo }: TasasPantallaProps) {
  const { tasas, cargando, error, recargar, registrarTasa, eliminarTasa } = useTasas();
  const { monedas, cargando: cargandoMonedas, error: errorMonedas, recargar: recargarMonedas, crearMoneda } = useMonedas();
  const { monedaBase } = useMonedaBase();
  const { fechaContable } = useFechaContable();
  // Patrimonio de hoy: solo para saber qué tasas usó el núcleo y marcarlas "Usada en tu patrimonio"
  const { patrimonio } = usePatrimonio(fechaContable);
  const idsUsadas = new Set((patrimonio?.tasas_utilizadas ?? []).map((t) => t.tasa_id ?? ""));

  // Ventana abierta: "tasa" (Registrar tasa de cambio), "moneda" (Crear moneda) o ninguna
  const [ventana, setVentana] = useState<"tasa" | "moneda" | null>(null);

  return (
    <>
      <CabeceraPagina
        titulo="Monedas y tasas"
        subtitulo="Registra tus tasas con fecha y fuente, y administra las monedas que usas."
      />

      <div className="page-contenido">
        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}

        <TablaTasas
          tasas={tasas}
          monedas={monedas}
          idsUsadas={idsUsadas}
          cargando={cargando}
          onRegistrar={() => setVentana("tasa")}
          onAbrirGrupo={onAbrirGrupo}
          onEliminar={eliminarTasa}
        />

        {errorMonedas && <MensajeError mensaje={errorMonedas.mensaje} onReintentar={recargarMonedas} />}

        <CatalogoMonedas
          monedas={monedas}
          monedaBase={monedaBase}
          cargando={cargandoMonedas}
          onAnadir={() => setVentana("moneda")}
        />
      </div>

      {/* Ventana "Registrar tasa de cambio"; al guardar, el hook recarga la tabla */}
      {ventana === "tasa" && <FormularioTasa onRegistrar={registrarTasa} onCerrar={() => setVentana(null)} />}

      {/* Ventana "Crear moneda"; al guardar, el hook recarga el catálogo */}
      {ventana === "moneda" && <FormularioMoneda onCrear={crearMoneda} onCerrar={() => setVentana(null)} />}
    </>
  );
}

export default TasasPantalla
