import { useState } from "react";
import { runAction } from "../../lib/api";
import type { ProgressEvent } from "./lib/types";
import { open } from "@tauri-apps/plugin-dialog";
import { convertFileSrc } from "@tauri-apps/api/core";

interface CacheProps {
  isTherePictures: boolean;
  picturesSelected: string[];
}

interface ImageInfoResult {
  width?: number;
  height?: number;
  size_bytes?: number;
  format?: string;
  [key: string]: unknown;
}

const Cache = ({ isTherePictures, picturesSelected }: CacheProps) => {
  const [infoByPath, setInfoByPath] = useState<Record<string, string>>({});
  const [loadingPath, setLoadingPath] = useState<string | null>(null);

  const handleMouseEnterCard = async (filePath: string) => {
    if (infoByPath[filePath] || loadingPath === filePath) return;

    setLoadingPath(filePath);
    try {
      const res = await runAction("image-info", [filePath], () => {});
      const formatted =
        typeof res === "string" ? res : JSON.stringify(res, null, 2);

      setInfoByPath((prev) => ({
        ...prev,
        [filePath]: formatted,
      }));
    } catch (err) {
      setInfoByPath((prev) => ({
        ...prev,
        [filePath]: `Error: ${String(err)}`,
      }));
    } finally {
      setLoadingPath(null);
    }
  };

  return (
    <div className="flex flex-col border-3 border-dashed border-blue-400 m-10 p-4 items-center justify-center min-h-60 gap-4">
      {!isTherePictures || picturesSelected.length === 0 ? (
        <span className="text-center text-xl font-semibold">
          No files selected...
        </span>
      ) : (
        <div className="grid grid-cols-4 gap-3 w-full">
          {picturesSelected.map((filePath, index) => {
            const fileName = filePath.split(/[/\\]/).pop() ?? filePath;
            const ext = fileName.split(".").pop()?.toUpperCase() ?? "";
            const isLoading = loadingPath === filePath;
            const infoText = infoByPath[filePath];

            return (
              <div
                key={`${filePath}-${index}`}
                onMouseEnter={() => handleMouseEnterCard(filePath)}
                className="group relative aspect-square w-full rounded-xl border-3 border-blue-500"
              >
                <div className="w-full h-full overflow-hidden rounded-[9px]">
                  <img
                    src={convertFileSrc(filePath)}
                    alt={fileName}
                    className="w-full h-full object-cover grayscale group-hover:grayscale-0 group-hover:scale-110 transition-all duration-300"
                  />
                </div>

                <div className="pointer-events-none opacity-0 group-hover:opacity-100 transition-opacity duration-150 absolute inset-x-0 bottom-0 bg-black/75 text-white px-2 py-1 rounded-b-[9px] flex items-center justify-between gap-1">
                  <span className="text-[11px] font-medium truncate">
                    {fileName}
                  </span>
                  <span className="text-[10px] px-1.5 py-0.2 rounded bg-blue-500 font-semibold shrink-0">
                    {ext}
                  </span>
                </div>

                <div
                  className="pointer-events-none invisible opacity-0 translate-y-2
                    group-hover:visible group-hover:opacity-100 group-hover:translate-y-0
                    transition-all duration-200 ease-out absolute bottom-full left-0 mb-1.5 z-20
                    w-48 rounded-lg border border-blue-400 bg-slate-950/95 text-white p-2 shadow-xl text-xs"
                >
                  <p className="font-semibold text-blue-300 truncate" title={fileName}>
                    {fileName}
                  </p>
                  <p className="text-[10px] text-slate-400 truncate" title={filePath}>
                    {filePath}
                  </p>
                  <pre className="whitespace-pre-wrap break-all font-mono text-[10px] text-slate-100 max-h-24 overflow-y-auto mt-1">
                    {isLoading
                      ? "Cargando info..."
                      : infoText ?? "Pasa el cursor para consultar"}
                  </pre>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};

type ImageActionMode =
  | "convert-png"
  | "convert-jpg"
  | "convert-webp"
  | "strip-exif"
  | "compress-image";

const IMAGE_MODES: { mode: ImageActionMode; label: string }[] = [
  { mode: "convert-png", label: ".PNG" },
  { mode: "convert-jpg", label: ".JPG" },
  { mode: "convert-webp", label: ".WEBP" },
  { mode: "strip-exif", label: "Strip EXIF" },
  { mode: "compress-image", label: "Compress" },
];

interface ConvertModeButtonProps {
  text: string;
  active: boolean;
  onClick: () => void;
}

const ConvertModeButton = ({ text, active, onClick }: ConvertModeButtonProps) => {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`rounded-lg px-5 py-2 text-lg font-semibold transition-all cursor-pointer rounded-lg border-3 
        border-blue-500 hover:scale-110 ${active? "text-blue-500" : ""}`}
    >
      {text}
    </button>
  );
};

interface OptionsProps {
  modeToConvert: ImageActionMode;
  onChangeMode: (mode: ImageActionMode) => void;
  picturesSelected: string[];
  onChangePictures: (paths: string[]) => void;

}

const Options = ({ modeToConvert, onChangeMode, picturesSelected, onChangePictures,}: OptionsProps) => {
  const [estado, setEstado] = useState<string>("");
  const [procesando, setProcesando] = useState<boolean>(false);

  const handleSelectFiles = async () => {
    const selected = await open({
      multiple: true,
      filters: [
        { name: "Imágenes", extensions: ["png", "jpg", "jpeg", "webp"] },
      ],
    });

    if (!selected) return;

    const nuevasRutas = Array.isArray(selected) ? selected : [selected];
    onChangePictures(Array.from(new Set([...picturesSelected, ...nuevasRutas])));
  };

  const handleConvertFiles = async () => {
    if (picturesSelected.length === 0) {
      setEstado("Choose a one picture first");
      return;
    }

    setProcesando(true);
    setEstado("Converting...");

    try {
      const resultado = await runAction(
        modeToConvert,
        picturesSelected,
        (event: ProgressEvent) => {
          if (event.kind === "progress") {
            setEstado(`${event.percent}% — ${event.message}`);
          } else if (event.kind === "finished") {
            setEstado(`Finished: ${event.output}`);
          } else if (event.kind === "failed") {
            setEstado(`Error: ${event.message}`);
          }
        },
      );
      //console.log("Final output:", resultado);
      onChangePictures([]);
    } catch (err) {
      setEstado(`Error: ${String(err)}`);
    } finally {
      setProcesando(false);
    }
  };

  return (
    <div className="flex flex-col m-15 rounded-lg border-2 border-blue-500">
      <p className="text-left m-10 text-4xl font-semibold">
        Configuration parameters
      </p>

      <span className="text-left text-xl mx-10 font-semibold">
        Select your mode
      </span>

      <div className="flex flex-wrap gap-2 mx-10 my-4 justify-center">
        {IMAGE_MODES.map(({ mode, label }) => (
          <ConvertModeButton
            key={mode}
            text={label}
            active={modeToConvert === mode}
            onClick={() => onChangeMode(mode)}
          />
        ))}
      </div>

      <div className="my-10 flex items-center gap-4 mx-5 self-center">
        <button
          type="button"
          onClick={handleSelectFiles}
          disabled={procesando}
          className="bg-blue-500 rounded-lg px-5 py-5 text-white font-semibold hover:scale-110 transition-all
            hover:drop-shadow-2xl/50 hover:drop-shadow-blue-400 disabled:opacity-50"
        >
          Add File
        </button>

        <button
          type="button"
          onClick={handleConvertFiles}
          disabled={procesando}
          className="bg-blue-500 rounded-lg px-7 py-5 text-white font-semibold hover:scale-110 transition-all
            hover:drop-shadow-2xl/50 hover:drop-shadow-blue-400 disabled:opacity-50"
        >
          {procesando ? "Converting..." : "Convert files!"}
        </button>
      </div>

      {estado && (
        <p className="mx-10 mb-6 text-sm font-medium break-all">
          {estado}
        </p>
      )}
    </div>
  );
};

const ImagesView = () => {
  const [picturesSelected, setPicturesSelected] = useState<string[]>([]);
  const [modeToConvert, setModeToConvert] = useState<ImageActionMode>("convert-png");

  return (
    <div className="flex flex-col w-full h-full">
      <div className="text-left my-5 mx-5">
        <span className="text-5xl font-semibold">Image Studio</span>
        <span className="mx-3 opacity-75">JBLauncher</span>
      </div>

      <div className="grid grid-cols-2 w-full h-full">
        <Cache
          isTherePictures={picturesSelected.length > 0}
          picturesSelected={picturesSelected}
        />

        <Options
          modeToConvert={modeToConvert}
          picturesSelected={picturesSelected}
          onChangePictures={setPicturesSelected}
          onChangeMode={setModeToConvert}
        />
      </div>
    </div>
  );
};

export default ImagesView;