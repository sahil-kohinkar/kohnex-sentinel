'use client';

import { useEffect, useState } from 'react';

interface ErrorAlertProps {
  message: string;
  onClose?: () => void;
  autoHide?: number;
}

export default function ErrorAlert({ message, onClose, autoHide }: ErrorAlertProps) {
  const [visible, setVisible] = useState(true);

  useEffect(() => {
    setVisible(true);
  }, [message]);

  useEffect(() => {
    if (autoHide && autoHide > 0) {
      const timer = setTimeout(() => {
        setVisible(false);
        onClose?.();
      }, autoHide);
      return () => clearTimeout(timer);
    }
  }, [autoHide, onClose]);

  if (!visible) return null;

  return (
    <div className="mb-4 flex items-start gap-3 rounded-lg border border-red-800/50 bg-red-950/40 px-4 py-3 text-sm text-red-300">
      <svg className="mt-0.5 h-4 w-4 flex-shrink-0 fill-current" viewBox="0 0 20 20">
        <path
          fillRule="evenodd"
          d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z"
          clipRule="evenodd"
        />
      </svg>
      <span className="flex-1">{message}</span>
      <button
        onClick={() => { setVisible(false); onClose?.(); }}
        className="ml-2 text-red-400 hover:text-red-200"
      >
        &times;
      </button>
    </div>
  );
}
