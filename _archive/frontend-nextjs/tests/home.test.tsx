import { describe, it, expect } from 'vitest'
import { render, screen } from '@testing-library/react'
import Home from '@/app/page'

describe('Home Page', () => {
  it('should render without crashing', () => {
    render(<Home />)
    // Basic smoke test - page renders
    expect(document.body).toBeTruthy()
  })
})
