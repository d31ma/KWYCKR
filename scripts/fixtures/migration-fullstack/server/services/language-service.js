// @ts-check

import LanguageRepository from '../repositories/language-repository.js';
import ByckrMachineRepository from '../repositories/byckr-machine-repository.js';

export default class LanguageService {
    /**
     * @param {{ repository?: LanguageRepository, byckrRepository?: ByckrMachineRepository }} [options]
     */
    constructor(options = {}) {
        this.repository = options.repository ?? new LanguageRepository();
        this.byckrRepository = options.byckrRepository ?? new ByckrMachineRepository();
    }

    /**
     * @param {Record<string, any>} request
     * @returns {Record<string, unknown>}
     */
    diagnostics(request) {
        return {
            message: 'Hello from Yon on Bun!',
            runtime: this.repository.runtime(),
            context: request.context,
            frontend: 'Tac',
            backend: 'Yon',
        };
    }

    /**
     * @param {Record<string, any>} request
     * @returns {Promise<Record<string, unknown>>}
     */
    async byckrDemo(request) {
        const requestId = String(request.context?.requestId ?? 'unknown');
        return await this.byckrRepository.demonstrateAll(requestId);
    }

    /**
     * @param {Record<string, any>} request
     * @returns {Record<string, unknown>}
     */
    createEcho(request) {
        return {
            message: 'Hello from Yon language service!',
            snapshot: this.repository.snapshot({ requestId: request.context?.requestId }),
        };
    }

    /**
     * @param {Record<string, any>} request
     * @returns {Record<string, unknown>}
     */
    updateEcho(request) {
        return {
            message: 'Hello from Yon on Bun!',
            method: 'PUT',
            context: request.context,
            snapshot: this.repository.snapshot({ requestId: request.context?.requestId }),
        };
    }
}
