<?php

namespace FlowPdf\Builders;

class ChartBuilder
{
    private array $chart = [];

    public function __construct(string $chartType = 'bar')
    {
        $this->chart = [
            'type' => 'chart',
            'chart_type' => $chartType,
            'width' => 400.0,
            'height' => 200.0,
            'theme' => 'light',
            'donut' => false,
        ];
    }

    public function title(string $title): self
    {
        $this->chart['title'] = $title;
        return $this;
    }

    public function labels(array $labels): self
    {
        $this->chart['labels'] = $labels;
        return $this;
    }

    public function categories(array $categories): self
    {
        $this->chart['categories'] = $categories;
        return $this;
    }

    public function values(array $values): self
    {
        $this->chart['values'] = $values;
        return $this;
    }

    public function series(array $series): self
    {
        $this->chart['series'] = $series;
        return $this;
    }

    public function addSeries(string $name, array $values, ?string $color = null): self
    {
        if (!isset($this->chart['series'])) {
            $this->chart['series'] = [];
        }
        $s = ['name' => $name, 'values' => $values];
        if ($color !== null) {
            $s['color'] = $color;
        }
        $this->chart['series'][] = $s;
        return $this;
    }

    public function size(float $width, float $height): self
    {
        $this->chart['width'] = $width;
        $this->chart['height'] = $height;
        return $this;
    }

    public function colors(array $colors): self
    {
        $this->chart['colors'] = $colors;
        return $this;
    }

    public function theme(string $theme): self
    {
        $this->chart['theme'] = $theme;
        return $this;
    }

    public function donut(bool $donut = true): self
    {
        $this->chart['donut'] = $donut;
        return $this;
    }

    public function showLegend(bool $show = true): self
    {
        $this->chart['show_legend'] = $show;
        return $this;
    }

    public function showGrid(bool $show = true): self
    {
        $this->chart['show_grid'] = $show;
        return $this;
    }

    public function showValues(bool $show = true): self
    {
        $this->chart['show_values'] = $show;
        return $this;
    }

    public function build(): array
    {
        return $this->chart;
    }
}
