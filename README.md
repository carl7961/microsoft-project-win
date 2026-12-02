<h1 align="center">Microsoft Project - Gantt-based Project Scheduling Suite for Windows 10/11</h1>

<p align="center"><i>Microsoft Project is project management software for task scheduling, resource allocation, and Gantt chart planning. The Windows desktop build runs the full planning surface locally, with file saves and sharing handled through the user's own Project Server or Project Online account.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-44cc11?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Microsoft Project on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://carl7961.github.io/microsoft-project-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Microsoft Project is a project planning application built around a task list, a resource sheet, and a Gantt chart that stay synchronised as you edit any one of them. The Windows desktop build installs the full editor locally, opens and saves MPP files on disk, and publishes to a connected Project Web Access instance when one is configured. Scheduling runs on the local machine; only publishing, checking in, and reporting move data off the workstation.

The installer registers file associations for .mpp files, adds a Project entry to the Start menu and shell context menus, and writes per-user settings under the roaming profile so the ribbon layout and recent file list follow the account. Choices left to the user include the default calendar, the schedule-from-start or schedule-from-finish setting, and whether to auto-schedule new tasks; the product pre-configures the standard calendar, the Gantt Chart view, and the default field mapping for published projects.

## Capabilities

* Runs the scheduling engine locally and recalculates the full task network when a duration, dependency, or constraint is edited.
* Renders the Gantt Chart, Task Usage, Resource Usage, and Network Diagram views from a single shared task and resource model.
* Levels overallocated resources using the built-in levelling dialog, with day-by-day or week-by-week granularity.
* Publishes and synchronises a project to a connected Project Web Access server through the Publish command on the ribbon.
* Exports plans to PDF, XPS, and Excel workbooks through the built-in export wizards and the Save As filters.
* Registers .mpp file association so double-clicking a plan in Explorer opens it in the desktop client.
* Connects to an SMTP or Exchange account to send task assignments and status requests as email from the Assign Resources and Team Planner surfaces.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 | Windows 11 22H2 or later |
| CPU | 1.6 GHz dual-core | 2.4 GHz quad-core |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 10 capable, 1280x768 | DirectX 12 capable, 1920x1080 |
| Storage | 4 GB free | 8 GB free on an SSD |
| Project Server | Project Online or Project Server 2019 for publishing | Project Server Subscription Edition |

## Edition Comparison

| Edition | Concurrent project files | Publish to server | Resource pool sharing | Best for |
|---|---|---|---|---|
| Project Standard | 1 open per window | No | No | Single-planner desktop scheduling without a server |
| Project Professional | 1 open per window | Yes, Project Online or Project Server | Yes, shared resource pool | Teams publishing plans to a central server |
| Project Online (browser) | 1 open per tab | N/A, hosted | N/A, hosted | Browser-only access without a desktop install |
| Project Server 2019 on-premises | 1 open per window | Yes, on-premises farm | Yes, enterprise resource pool | Organisations running their own Project Server farm |

Pick Standard when all planning stays on one workstation and files travel by email or file share. Pick Professional when plans must publish to Project Online or a Project Server farm and share an enterprise resource pool across projects.

## Configuration Reference

Per-user and machine-wide settings live in these locations on a standard install.

| Path | Purpose |
|---|---|
| `%APPDATA%\Microsoft\MS Project` | User profile, ribbon customisations, and recent file list |
| `%LOCALAPPDATA%\Microsoft\Office\16.0\OfficeFileCache` | Cached copies of published and checked-out projects |
| `%PROGRAMDATA%\Microsoft\Office\16.0\Client\Cache` | Machine-wide Office cache shared by all users |
| `%APPDATA%\Microsoft\MS Project\15.0\Cache` | Local cache of Project Server project data |
| `%LOCALAPPDATA%\Temp\MSProject` | Temporary files written during import and export |
| `%PROGRAMDATA%\Microsoft\Project Server` | Server-side configuration when Project Server is installed locally |

## Everyday Usage

* Open a plan from the File menu, Recent list, or by double-clicking the .mpp file in Explorer.
* Press Ctrl+Shift+F5 to recalculate the schedule after adding or reordering tasks.
* Open the Resource Sheet, enter assignment units, then run Resource, Level All to resolve overallocations.
* Click Publish on the Project Server ribbon group to send the current plan to the connected Project Web Access instance.

## FAQ

### What file format does the desktop client save plans in?

The native format is .mpp, a binary container that stores tasks, resources, assignments, calendars, and views in a single file. The Save As dialog also writes XML, CSV, PDF, and XPS, and can write to a SharePoint document library when one is connected.

### Can two planners open the same .mpp file at once?

Not safely. The desktop client does not lock the file on the network share, so two planners editing the same .mpp risk the second save overwriting the first. Shared editing goes through Project Server or Project Online check-out, which enforces a single editor per published project.

### Does resource levelling change the underlying task dates permanently?

Levelling inserts delay values into the plan and shifts start dates for the levelled tasks; it does not delete dependencies or change durations. Running Clear Levelling from the same dialog removes the inserted delays and returns the plan to its pre-levelling dates.

### How does the client behave when the Project Server connection drops?

The desktop client keeps working against the local cache under `%APPDATA%\Microsoft\MS Project\15.0\Cache` and marks the project as offline. Publishing and check-in queue until the connection returns, at which point the pending operations are sent in order.

## Notes

Microsoft Project is a product of Microsoft Corporation. Windows, Project Server, Project Online, and the .mpp file format are trademarks of Microsoft. This page describes the Windows desktop client and does not redistribute any Microsoft binaries.