// Stands in for the flatbuffers runtime package, which is not installed where
// scripts/languages.sh runs: just enough for tsc to resolve the names that the
// generated code imports, so that its own imports are what gets checked.
declare module 'flatbuffers' {
  export type Offset = number;
  export const SIZEOF_INT: number;
  export const SIZEOF_SHORT: number;
  export const SIZE_PREFIX_LENGTH: number;
  export const FILE_IDENTIFIER_LENGTH: number;
  export enum Encoding { UTF8_BYTES = 1, UTF16_STRING = 2 }
  export class Table { bb: ByteBuffer; bb_pos: number }
  export class ByteBuffer {
    constructor(bytes: Uint8Array);
    [member: string]: any;
  }
  export class Builder {
    constructor(initialSize?: number);
    [member: string]: any;
  }
}
