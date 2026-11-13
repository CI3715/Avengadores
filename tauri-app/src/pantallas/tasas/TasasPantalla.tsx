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
import { fechaDeHoy } from "../../utilidades/fechas";
import type { RegistrarTasaPayload } from "../../tipos/tasa";
import type { GrupoTasas } from "./gruposTasa";
import "./tasas.css";

interface TasasPantallaProps {
  onAbrirGrupo: (grupo: GrupoTasas) => void; // abre el historial de una fuente y par (ej. "BCV · USD → VES")
}

function TasasPantalla({ onAbrirGrupo }: TasasPantallaProps) {
  const { tasas, cargando, error, recargar, registrarTasa, eliminarTasa } = useTasas();
  const { monedas, cargando: cargandoMonedas, error: errorMonedas, recargar: recargarMonedas, crearMoneda } = useMonedas();
  const { monedaBase } = useMonedaBase();
  // Patrimonio de hoy: solo para saber qué tasas usó el núcleo y marcarlas "Usada en tu patrimonio"
  const { patrimonio, recargar: recargarPatrimonio } = usePatrimonio(fechaDeHoy());
  const idsUsadas = new Set((patrimonio?.tasas_utilizadas ?? []).map((t) => t.tasa_id ?? ""));

  // Ventana abierta: "tasa" (Registrar tasa de cambio), "moneda" (Crear moneda) o ninguna
  const [ventana, setVentana] = useState<"tasa" | "moneda" | null>(null);

  // Registra la tasa y vuelve a pedir el patrimonio, porque la nueva tasa puede pasar a ser la usada
  async function registrarYActualizar(payload: RegistrarTasaPayload) {
    const tasa = await registrarTasa(payload);
    await recargarPatrimonio();
    return tasa;
  }

  // Elimina la tasa y vuelve a pedir el patrimonio, porque puede haber dejado de usarse
  async function eliminarYActualizar(tasaId: string) {
    await eliminarTasa(tasaId);
    await recargarPatrimonio();
  }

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
          onEliminar={eliminarYActualizar}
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
      {ventana === "tasa" && <FormularioTasa onRegistrar={registrarYActualizar} onCerrar={() => setVentana(null)} />}

      {/* Ventana "Crear moneda"; al guardar, el hook recarga el catálogo */}
      {ventana === "moneda" && <FormularioMoneda onCrear={crearMoneda} onCerrar={() => setVentana(null)} />}
    </>
  );
}

export default TasasPantalla
