# Nursery Management Platform

## Overview

A web application designed to streamline nursery management operations by providing a centralized, visual, and collaborative planning system. Built with Leptos and Axum, the platform replaces error-prone spreadsheet workflows with an interactive map-based interface for managing nursery layouts, plant zones, and operational tasks.

## Description

This project was developed to address real-world operational challenges within a nursery environment. Employees previously relied on large Excel spreadsheets, handwritten notes, and informal sketches to track layout changes and maintenance activities, resulting in inefficient workflows and inconsistent data.

The application provides a shared source of truth for the entire team, enabling users to visualize the nursery layout, reorganize growing areas, manage operational data, and track maintenance activities through a modern web interface.

## Technical Stack

### Frontend

* **Leptos**: Reactive Rust framework used to build an interactive and performant user interface
* **Leptos Router**: Client-side and server-side routing
* **Stylance**: Type-safe styling and CSS management

### Backend

* **Axum**: High-performance web framework built on Tokio
* **Tokio**: Asynchronous runtime powering concurrent operations
* **SQLx**: Compile-time checked database queries with SQLite
* **Serde**: Serialization and deserialization of application data

### Security & Authentication

* **Argon2**: Secure password hashing
* **UUID**: Unique identifier generation for application entities
* **Cookies & Session Management**: User authentication and access control

### Architecture

* **Server-Side Rendering (SSR)** with Leptos and Axum
* **Full-Stack Rust Application**
* **SQLite Database**
* **Modular and Maintainable Codebase**
* **Type-Safe End-to-End Development**

## Features

* User management system (create, update, and remove users)
* Authentication and access control
* Interactive nursery map visualization
* Real-time layout planning and reorganization
* Move, rotate, resize, and create growing zones
* Management of zone metadata such as name, category, identifier, and shape
* Irrigation activity tracking and history
* Centralized operational data accessible to all team members
* Visual representation of planned layouts for field execution
* Improved onboarding by helping new employees quickly locate plants and understand the nursery organization

## Challenges Solved

The platform replaces a workflow that depended on:

* Large Excel spreadsheets used as 2D maps
* Manual updates that were slow and difficult to maintain
* Hand-drawn plans on paper
* Informal sketches shared through mobile devices

By digitizing the entire planning process, the application significantly improves data consistency, team collaboration, and operational efficiency.

## Project Status

Actively developed and used as a foundation for future operational features and workflow automation within the organization.
