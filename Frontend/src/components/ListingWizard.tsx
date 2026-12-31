'use client';

import React, { useState } from 'react';
import dynamic from 'next/dynamic';
import { useRouter } from 'next/navigation';
import { Building2, Home, Layers, LocateFixed, Plus, Trash2, UploadCloud } from 'lucide-react';
import type { ApiResponse, ImageItem, ListingIntent, NearbyPlace, Property } from '@/lib/types';
import { useApp } from './AppShell';
import { apiProxy } from '@/lib/api-client';
import {
  CENTRAL_SERVICE_OPTIONS,
  FURNITURE_OPTIONS,
  THAI_PROVINCES,
} from '@/lib/provinces';
import { getPropertyTypeLabel, getRentSuffix, getSizeUnit, resolveImageUrl } from '@/lib/property-helpers';
import { formatPrice } from '@/lib/currency';

const LeafletMap = dynamic(() => import('./LeafletMap'), { ssr: false });

export function ListingWizard({ initialProperty }: { initialProperty?: Property }) {
  const router = useRouter();
  const { user, locale, currency, exchangeRates, dict, toast } = useApp();
  const isEdit = Boolean(initialProperty);

  const [step, setStep] = useState(isEdit ? 1 : 0);
  const [propertyType, setPropertyType] = useState<1 | 2 | 3>(initialProperty?.property_type ?? 1);
  const [listingIntent, setListingIntent] = useState<ListingIntent>(
    initialProperty?.listing_intent === 'rent' ? 'rent' : 'sale'
  );
  const [name, setName] = useState(initialProperty?.name ?? '');
  const [projectName, setProjectName] = useState(initialProperty?.project_name ?? '');
  const [building, setBuilding] = useState(initialProperty?.building ?? '');
  const [price, setPrice] = useState(initialProperty ? String(initialProperty.price) : '');
  const [rentDeposit, setRentDeposit] = useState(
    initialProperty?.rent_deposit != null ? String(initialProperty.rent_deposit) : ''
  );
  const [minLeaseMonths, setMinLeaseMonths] = useState(
    initialProperty?.min_lease_months != null ? String(initialProperty.min_lease_months) : '12'
  );
  const [propertySize, setPropertySize] = useState(initialProperty ? String(initialProperty.property_size) : '');
  const [familySize, setFamilySize] = useState<1 | 2 | 3>(initialProperty?.family_size ?? 1);
  const [bedrooms, setBedrooms] = useState(String(initialProperty?.bedrooms ?? 2));
  const [bathrooms, setBathrooms] = useState(String(initialProperty?.bathrooms ?? 1));
  const [floors, setFloors] = useState(String(initialProperty?.floors ?? 1));
  const [parkingSpaces, setParkingSpaces] = useState(String(initialProperty?.parking_spaces ?? 1));
  const [yearBuilt, setYearBuilt] = useState(String(initialProperty?.year_built ?? 2024));
  const [detail, setDetail] = useState(initialProperty?.detail ?? '');
  const [furniture, setFurniture] = useState<string[]>(initialProperty?.furniture ?? []);
  const [centralServices, setCentralServices] = useState<string[]>(initialProperty?.central_services ?? []);
  const [latitude, setLatitude] = useState(initialProperty?.latitude ?? 13.750573);
  const [longitude, setLongitude] = useState(initialProperty?.longitude ?? 100.498519);
  const [address, setAddress] = useState(initialProperty?.address ?? '');
  const [landmark, setLandmark] = useState(initialProperty?.landmark ?? '');
  const [subDistrict, setSubDistrict] = useState(initialProperty?.sub_district ?? '');
  const [district, setDistrict] = useState(initialProperty?.district ?? '');
  const [province, setProvince] = useState(initialProperty?.province ?? 'กรุงเทพมหานคร');
  const [zipCode, setZipCode] = useState(initialProperty?.zip_code ?? '');
  const [nearbyPlaces, setNearbyPlaces] = useState<NearbyPlace[]>(initialProperty?.nearby_places ?? []);
  const [outsideImages, setOutsideImages] = useState<ImageItem[]>(initialProperty?.outside_images ?? []);
  const [insideImages, setInsideImages] = useState<ImageItem[]>(initialProperty?.inside_images ?? []);
  const [virtualTourUrl, setVirtualTourUrl] = useState(initialProperty?.virtual_tour_url ?? '');
  const [videoTourUrl, setVideoTourUrl] = useState(initialProperty?.video_tour_url ?? '');
  const [estimateRange, setEstimateRange] = useState<{ min: number; mid: number; max: number; count: number } | null>(null);
  const [estimating, setEstimating] = useState(false);
  const [uploadingOut, setUploadingOut] = useState(false);
  const [uploadingIn, setUploadingIn] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');

  const toggleItem = (list: string[], setList: (v: string[]) => void, value: string) => {
    setList(list.includes(value) ? list.filter((i) => i !== value) : [...list, value]);
  };

  const handleUpload = async (files: FileList | null, category: 'outside' | 'inside') => {
    if (!files || files.length === 0) return;
    const setter = category === 'outside' ? setUploadingOut : setUploadingIn;
    setter(true);
    try {
      const formData = new FormData();
      Array.from(files).slice(0, 5).forEach((file) => formData.append('files', file));
      const res = await apiProxy<ApiResponse<{ urls: ImageItem[] }>>(
        `uploads/images?category=${category}`,
        { method: 'POST', body: formData }
      );
      if (category === 'outside') {
        setOutsideImages((prev) => [...prev, ...res.data.urls].slice(0, 5));
      } else {
        setInsideImages((prev) => [...prev, ...res.data.urls].slice(0, 5));
      }
    } catch (err) {
      toast(err instanceof Error ? err.message : 'Upload failed', 'error');
    } finally {
      setter(false);
    }
  };

  const handleUseGps = () => {
    if (!navigator.geolocation) return;
    navigator.geolocation.getCurrentPosition(
      (pos) => {
        setLatitude(Number(pos.coords.latitude.toFixed(6)));
        setLongitude(Number(pos.coords.longitude.toFixed(6)));
      },
      () => toast('Unable to access GPS location', 'error')
    );
  };

  const handleEstimatePrice = async () => {
    const sizeNum = Number(propertySize);
    if (!sizeNum || sizeNum <= 0) {
      toast(dict.propertySize, 'info');
      return;
    }
    setEstimating(true);
    try {
      const qs = new URLSearchParams({
        province,
        district: district.trim(),
        property_type: String(propertyType),
        listing_intent: listingIntent,
        property_size: String(sizeNum),
      });
      const res = await apiProxy<ApiResponse<import('@/lib/types').PriceEstimateResponse>>(
        `reference/price-estimate?${qs.toString()}`
      );
      if (res?.data) {
        setEstimateRange({
          min: res.data.estimated_min_price,
          mid: res.data.estimated_mid_price,
          max: res.data.estimated_max_price,
          count: res.data.comparable_count,
        });
      }
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setEstimating(false);
    }
  };

  const handlePublish = async () => {
    if (name.trim().length < 3 || Number(price) < 0 || Number(propertySize) <= 0) {
      setError('Please fill in name, valid price, and positive property size.');
      setStep(1);
      return;
    }
    setSaving(true);
    setError('');
    try {
      const payload = {
        name: name.trim(),
        project_name: propertyType === 3 ? projectName.trim() || null : null,
        building: propertyType === 3 ? building.trim() || null : null,
        property_type: propertyType,
        listing_intent: listingIntent,
        status: initialProperty?.status ?? 1,
        price: Math.round(Number(price)),
        rent_deposit: listingIntent === 'rent' && rentDeposit ? Math.round(Number(rentDeposit)) : null,
        min_lease_months: listingIntent === 'rent' && minLeaseMonths ? Number(minLeaseMonths) : null,
        property_size: Number(propertySize),
        family_size: familySize,
        bedrooms: Number(bedrooms) || 0,
        bathrooms: Number(bathrooms) || 0,
        floors: Number(floors) || 1,
        parking_spaces: Number(parkingSpaces) || 0,
        year_built: Number(yearBuilt) || null,
        detail: detail.trim(),
        latitude,
        longitude,
        address: address.trim(),
        landmark: landmark.trim(),
        sub_district: subDistrict.trim(),
        district: district.trim(),
        province,
        zip_code: zipCode.trim(),
        furniture,
        central_services: centralServices,
        nearby_places: nearbyPlaces.filter((n) => n.name.trim()),
        outside_images: outsideImages,
        inside_images: insideImages,
        virtual_tour_url: virtualTourUrl.trim() || null,
        video_tour_url: videoTourUrl.trim() || null,
        contact_email: initialProperty?.contact_email ?? user?.email,
      };
      const res = isEdit
        ? await apiProxy<ApiResponse<Property>>(`properties/${initialProperty!.id}`, {
            method: 'PUT',
            body: JSON.stringify(payload),
          })
        : await apiProxy<ApiResponse<Property>>('properties', {
            method: 'POST',
            body: JSON.stringify(payload),
          });
      toast(
        res.data.review_status === 'pending'
          ? dict.listingSubmitted
          : isEdit
            ? dict.saveChanges
            : dict.publishListing,
        'success'
      );
      router.push(`/properties/${res.data.slug}`);
      router.refresh();
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to save listing';
      setError(/open listings/.test(message) ? dict.listingLimitReached : message);
    } finally {
      setSaving(false);
    }
  };

  const steps = [dict.wizardStep1, dict.wizardStep2, dict.wizardStep3];
  const unit = getSizeUnit(propertyType, locale);
  const allUploaded = [...outsideImages, ...insideImages];
  const validNearby = nearbyPlaces.filter((n) => n.name.trim());

  return (
    <div style={{ maxWidth: 920, margin: '0 auto' }}>
      <div style={{ display: 'flex', gap: '0.6rem', marginBottom: '1.5rem', flexWrap: 'wrap' }}>
        {steps.map((label, i) => (
          <button
            key={label}
            type="button"
            className={`btn btn-sm ${step === i ? 'btn-primary' : 'btn-secondary'}`}
            onClick={() => setStep(i)}
          >
            {i + 1}. {label}
          </button>
        ))}
      </div>

      {error ? <div className="alert alert-error" style={{ marginBottom: '1rem' }}>{error}</div> : null}

      {step === 0 ? (
        <div className="card" style={{ padding: '1.75rem', display: 'flex', flexDirection: 'column', gap: '1.25rem' }}>
          <h2 style={{ margin: 0 }}>{dict.wizardStep1}</h2>

          <div style={{ display: 'flex', gap: '0.6rem', flexWrap: 'wrap' }}>
            {(['sale', 'rent'] as const).map((it) => (
              <button
                key={it}
                type="button"
                className={`btn ${listingIntent === it ? 'btn-accent' : 'btn-secondary'}`}
                onClick={() => setListingIntent(it)}
              >
                {it === 'rent' ? dict.intentRent : dict.intentSale}
              </button>
            ))}
          </div>

          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(200px, 1fr))', gap: '1rem' }}>
            {[
              { type: 1 as const, label: dict.typeSingleHouse, Icon: Home },
              { type: 2 as const, label: dict.typeTownhouse, Icon: Layers },
              { type: 3 as const, label: dict.typeCondo, Icon: Building2 },
            ].map(({ type, label, Icon }) => (
              <button
                key={type}
                type="button"
                className="card"
                style={{
                  padding: '2rem 1rem',
                  cursor: 'pointer',
                  display: 'flex',
                  flexDirection: 'column',
                  alignItems: 'center',
                  gap: '0.75rem',
                  borderColor: propertyType === type ? 'var(--primary)' : 'var(--border)',
                  background: propertyType === type ? 'var(--primary-soft)' : 'var(--surface)',
                }}
                onClick={() => {
                  setPropertyType(type);
                  setStep(1);
                }}
              >
                <Icon size={34} color="var(--primary)" />
                <strong>{label}</strong>
              </button>
            ))}
          </div>
        </div>
      ) : null}

      {step === 1 ? (
        <div className="card" style={{ padding: '1.75rem', display: 'flex', flexDirection: 'column', gap: '1.25rem' }}>
          <h2 style={{ margin: 0 }}>
            {dict.wizardStep2} ({getPropertyTypeLabel(propertyType, locale)} · {listingIntent === 'rent' ? dict.intentRent : dict.intentSale})
          </h2>

          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(210px, 1fr))', gap: '0.9rem' }}>
            <label className="field" style={{ gridColumn: '1 / -1' }}>
              <span className="field-label">{dict.listingTitle} *</span>
              <input className="input" required value={name} onChange={(e) => setName(e.target.value)} />
            </label>

            {propertyType === 3 ? (
              <>
                <label className="field">
                  <span className="field-label">{dict.projectName}</span>
                  <input className="input" value={projectName} onChange={(e) => setProjectName(e.target.value)} />
                </label>
                <label className="field">
                  <span className="field-label">{dict.building}</span>
                  <input className="input" value={building} onChange={(e) => setBuilding(e.target.value)} />
                </label>
              </>
            ) : null}

            <label className="field">
              <span className="field-label">{listingIntent === 'rent' ? dict.monthlyRent : dict.loanPrice} *</span>
              <input className="input" type="number" min={0} required value={price} onChange={(e) => setPrice(e.target.value)} />
            </label>

            {listingIntent === 'rent' ? (
              <>
                <label className="field">
                  <span className="field-label">{dict.rentDeposit}</span>
                  <input className="input" type="number" min={0} value={rentDeposit} onChange={(e) => setRentDeposit(e.target.value)} />
                </label>
                <label className="field">
                  <span className="field-label">{dict.minLeaseMonths}</span>
                  <input className="input" type="number" min={1} max={120} value={minLeaseMonths} onChange={(e) => setMinLeaseMonths(e.target.value)} />
                </label>
              </>
            ) : null}

            <label className="field">
              <span className="field-label">{dict.propertySize} ({unit}) *</span>
              <input className="input" type="number" min={1} step="0.1" required value={propertySize} onChange={(e) => setPropertySize(e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.familySize}</span>
              <select className="select" value={familySize} onChange={(e) => setFamilySize(Number(e.target.value) as 1 | 2 | 3)}>
                <option value={1}>2-4</option>
                <option value={2}>5-8</option>
                <option value={3}>8+</option>
              </select>
            </label>
            <label className="field">
              <span className="field-label">{dict.bedrooms}</span>
              <input className="input" type="number" min={0} max={50} value={bedrooms} onChange={(e) => setBedrooms(e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.bathrooms}</span>
              <input className="input" type="number" min={0} max={50} value={bathrooms} onChange={(e) => setBathrooms(e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.floors}</span>
              <input className="input" type="number" min={0} max={100} value={floors} onChange={(e) => setFloors(e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.parking}</span>
              <input className="input" type="number" min={0} max={20} value={parkingSpaces} onChange={(e) => setParkingSpaces(e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.yearBuilt}</span>
              <input className="input" type="number" min={1900} max={2100} value={yearBuilt} onChange={(e) => setYearBuilt(e.target.value)} />
            </label>
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: '0.75rem', flexWrap: 'wrap', padding: '0.75rem 0.9rem', background: 'var(--surface-alt)', borderRadius: 10 }}>
            <button type="button" className="btn btn-secondary btn-sm" disabled={estimating} onClick={() => void handleEstimatePrice()}>
              {estimating ? dict.loading : dict.estimatePriceBtn}
            </button>
            {estimateRange ? (
              <span style={{ fontSize: '0.88rem', color: 'var(--text)' }}>
                {dict.marketFairRange}:{' '}
                <strong>
                  {formatPrice(estimateRange.min, currency, locale, exchangeRates.rates)} –{' '}
                  {formatPrice(estimateRange.max, currency, locale, exchangeRates.rates)}
                </strong>{' '}
                ({dict.marketSamples} {estimateRange.count})
              </span>
            ) : null}
          </div>

          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(240px, 1fr))', gap: '0.85rem' }}>
            <label className="field">
              <span className="field-label">{dict.virtualTourUrlLabel}</span>
              <input
                className="input"
                type="url"
                placeholder="https://my.matterport.com/show/?m=..."
                value={virtualTourUrl}
                onChange={(e) => setVirtualTourUrl(e.target.value)}
              />
            </label>
            <label className="field">
              <span className="field-label">{dict.videoTourUrlLabel}</span>
              <input
                className="input"
                type="url"
                placeholder="https://www.youtube.com/watch?v=..."
                value={videoTourUrl}
                onChange={(e) => setVideoTourUrl(e.target.value)}
              />
            </label>
          </div>

          <label className="field">
            <span className="field-label">{dict.description}</span>
            <textarea className="textarea" value={detail} onChange={(e) => setDetail(e.target.value)} />
          </label>

          <div>
            <h4 style={{ margin: '0 0 0.5rem' }}>{dict.furniture}</h4>
            <div style={{ display: 'flex', flexWrap: 'wrap', gap: '0.5rem' }}>
              {FURNITURE_OPTIONS.map((item) => (
                <label key={item} className="chip" style={{ cursor: 'pointer' }}>
                  <input type="checkbox" checked={furniture.includes(item)} onChange={() => toggleItem(furniture, setFurniture, item)} />
                  <span>{item}</span>
                </label>
              ))}
            </div>
          </div>

          <div>
            <h4 style={{ margin: '0 0 0.5rem' }}>{dict.centralServices}</h4>
            <div style={{ display: 'flex', flexWrap: 'wrap', gap: '0.5rem' }}>
              {CENTRAL_SERVICE_OPTIONS.map((item) => (
                <label key={item} className="chip" style={{ cursor: 'pointer' }}>
                  <input type="checkbox" checked={centralServices.includes(item)} onChange={() => toggleItem(centralServices, setCentralServices, item)} />
                  <span>{item}</span>
                </label>
              ))}
            </div>
          </div>

          <div>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '0.5rem' }}>
              <h4 style={{ margin: 0 }}>{dict.location}</h4>
              <button type="button" className="btn btn-secondary btn-sm" onClick={handleUseGps}>
                <LocateFixed size={14} /> {dict.useCurrentLocation}
              </button>
            </div>
            <LeafletMap
              latitude={latitude}
              longitude={longitude}
              interactive
              height={280}
              onChange={(lat, lng) => {
                setLatitude(lat);
                setLongitude(lng);
              }}
            />
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(190px, 1fr))', gap: '0.85rem', marginTop: '0.85rem' }}>
              <label className="field">
                <span className="field-label">{dict.searchProvinceLabel} *</span>
                <select className="select" value={province} onChange={(e) => setProvince(e.target.value)}>
                  {THAI_PROVINCES.map((p) => (
                    <option key={p} value={p}>{p}</option>
                  ))}
                </select>
              </label>
              <label className="field">
                <span className="field-label">{dict.district}</span>
                <input className="input" value={district} onChange={(e) => setDistrict(e.target.value)} />
              </label>
              <label className="field">
                <span className="field-label">{dict.subDistrict}</span>
                <input className="input" value={subDistrict} onChange={(e) => setSubDistrict(e.target.value)} />
              </label>
              <label className="field">
                <span className="field-label">{dict.zipCode}</span>
                <input className="input" maxLength={5} value={zipCode} onChange={(e) => setZipCode(e.target.value)} />
              </label>
              <label className="field">
                <span className="field-label">{dict.address}</span>
                <input className="input" value={address} onChange={(e) => setAddress(e.target.value)} />
              </label>
              <label className="field">
                <span className="field-label">{dict.landmark}</span>
                <input className="input" value={landmark} onChange={(e) => setLandmark(e.target.value)} />
              </label>
            </div>
          </div>

          <div>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '0.5rem' }}>
              <h4 style={{ margin: 0 }}>{dict.nearbyPlaces}</h4>
              <button
                type="button"
                className="btn btn-secondary btn-sm"
                onClick={() => setNearbyPlaces((p) => [...p, { name: '', distance_meters: 500 }])}
              >
                <Plus size={14} /> {dict.addNearbyPlace}
              </button>
            </div>
            {nearbyPlaces.map((np, i) => (
              <div key={i} style={{ display: 'flex', gap: '0.5rem', marginBottom: '0.5rem' }}>
                <input
                  className="input"
                  placeholder={dict.nearbyPlaces}
                  value={np.name}
                  onChange={(e) =>
                    setNearbyPlaces((prev) =>
                      prev.map((row, idx) => (idx === i ? { ...row, name: e.target.value } : row))
                    )
                  }
                />
                <input
                  className="input"
                  style={{ maxWidth: 150 }}
                  type="number"
                  min={0}
                  placeholder={dict.distanceMeters}
                  value={np.distance_meters}
                  onChange={(e) =>
                    setNearbyPlaces((prev) =>
                      prev.map((row, idx) =>
                        idx === i ? { ...row, distance_meters: Number(e.target.value) || 0 } : row
                      )
                    )
                  }
                />
                <button
                  type="button"
                  className="btn btn-secondary btn-sm"
                  onClick={() => setNearbyPlaces((prev) => prev.filter((_, idx) => idx !== i))}
                >
                  <Trash2 size={15} />
                </button>
              </div>
            ))}
          </div>

          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(260px, 1fr))', gap: '1rem' }}>
            <div>
              <h4 style={{ margin: '0 0 0.4rem' }}>{dict.outsidePhotos}</h4>
              <label className="btn btn-secondary btn-sm" style={{ cursor: 'pointer' }}>
                <UploadCloud size={15} /> {uploadingOut ? dict.loading : dict.outsidePhotos}
                <input type="file" multiple accept="image/jpeg,image/png,image/webp" hidden onChange={(e) => handleUpload(e.target.files, 'outside')} />
              </label>
              <div style={{ display: 'flex', gap: '0.45rem', flexWrap: 'wrap', marginTop: '0.55rem' }}>
                {outsideImages.map((img, i) => (
                  <div key={img.original + i} style={{ position: 'relative' }}>
                    <img src={resolveImageUrl(img.thumbnail || img.original)} alt="" style={{ width: 78, height: 56, objectFit: 'cover', borderRadius: 6 }} />
                    <button
                      type="button"
                      onClick={() => setOutsideImages((p) => p.filter((_, idx) => idx !== i))}
                      style={{ position: 'absolute', top: -6, right: -6, width: 20, height: 20, borderRadius: '50%', border: 'none', background: '#dc2626', color: '#fff', cursor: 'pointer', fontSize: 11 }}
                    >
                      ×
                    </button>
                  </div>
                ))}
              </div>
            </div>

            <div>
              <h4 style={{ margin: '0 0 0.4rem' }}>{dict.insidePhotos}</h4>
              <label className="btn btn-secondary btn-sm" style={{ cursor: 'pointer' }}>
                <UploadCloud size={15} /> {uploadingIn ? dict.loading : dict.insidePhotos}
                <input type="file" multiple accept="image/jpeg,image/png,image/webp" hidden onChange={(e) => handleUpload(e.target.files, 'inside')} />
              </label>
              <div style={{ display: 'flex', gap: '0.45rem', flexWrap: 'wrap', marginTop: '0.55rem' }}>
                {insideImages.map((img, i) => (
                  <div key={img.original + i} style={{ position: 'relative' }}>
                    <img src={resolveImageUrl(img.thumbnail || img.original)} alt="" style={{ width: 78, height: 56, objectFit: 'cover', borderRadius: 6 }} />
                    <button
                      type="button"
                      onClick={() => setInsideImages((p) => p.filter((_, idx) => idx !== i))}
                      style={{ position: 'absolute', top: -6, right: -6, width: 20, height: 20, borderRadius: '50%', border: 'none', background: '#dc2626', color: '#fff', cursor: 'pointer', fontSize: 11 }}
                    >
                      ×
                    </button>
                  </div>
                ))}
              </div>
            </div>
          </div>
          <p style={{ margin: 0, fontSize: '0.82rem', color: 'var(--text-subtle)' }}>{dict.uploadImagesHint}</p>

          <div style={{ display: 'flex', justifyContent: 'space-between' }}>
            <button type="button" className="btn btn-secondary" onClick={() => setStep(0)}>
              {dict.prevPage}
            </button>
            <button type="button" className="btn btn-primary" onClick={() => setStep(2)}>
              {dict.nextPage}
            </button>
          </div>
        </div>
      ) : null}

      {step === 2 ? (
        <div className="card" style={{ padding: '1.75rem', display: 'flex', flexDirection: 'column', gap: '1rem' }}>
          <h2 style={{ margin: 0 }}>{dict.wizardStep3}</h2>
          <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap' }}>
            <span className="badge badge-ready">
              {listingIntent === 'rent' ? dict.intentRent : dict.intentSale}
            </span>
            <span className="badge badge-type">{getPropertyTypeLabel(propertyType, locale)}</span>
          </div>
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(200px, 1fr))', gap: '0.75rem' }}>
            <div><strong>{name || '-'}</strong></div>
            <div>
              {formatPrice(Number(price) || 0, currency, locale, exchangeRates.rates)}
              {listingIntent === 'rent' ? getRentSuffix(locale) : ''}
            </div>
            <div>{propertySize} {unit}</div>
            <div>{[district, province].filter(Boolean).join(', ')}</div>
            <div>{bedrooms} {dict.bedrooms} · {bathrooms} {dict.bathrooms} · {parkingSpaces} {dict.parking}</div>
            <div>{dict.nearbyCount}: {validNearby.length}</div>
            {propertyType === 3 && (projectName || building) ? (
              <div>{dict.projectName}: {[projectName, building].filter(Boolean).join(' / ')}</div>
            ) : null}
            {listingIntent === 'rent' && rentDeposit ? (
              <div>{dict.rentDeposit}: {formatPrice(Number(rentDeposit) || 0, currency, locale, exchangeRates.rates)}</div>
            ) : null}
            {listingIntent === 'rent' && minLeaseMonths ? (
              <div>{dict.minLeaseMonths}: {minLeaseMonths}</div>
            ) : null}
          </div>

          {allUploaded.length > 0 ? (
            <div>
              <h4 style={{ margin: '0.25rem 0 0.5rem' }}>
                {dict.imagesCount} ({allUploaded.length})
              </h4>
              <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap' }}>
                {allUploaded.map((img, i) => (
                  <img
                    key={img.original + i}
                    src={resolveImageUrl(img.thumbnail || img.original)}
                    alt=""
                    style={{ width: 96, height: 68, objectFit: 'cover', borderRadius: 8, border: '1px solid var(--border)' }}
                  />
                ))}
              </div>
            </div>
          ) : null}

          <p style={{ color: 'var(--text-muted)', whiteSpace: 'pre-wrap' }}>{detail || '-'}</p>
          <div style={{ display: 'flex', justifyContent: 'space-between' }}>
            <button type="button" className="btn btn-secondary" onClick={() => setStep(1)}>
              {dict.prevPage}
            </button>
            <button type="button" className="btn btn-accent" disabled={saving} onClick={handlePublish}>
              {saving ? dict.loading : isEdit ? dict.saveChanges : dict.publishListing}
            </button>
          </div>
        </div>
      ) : null}
    </div>
  );
}
