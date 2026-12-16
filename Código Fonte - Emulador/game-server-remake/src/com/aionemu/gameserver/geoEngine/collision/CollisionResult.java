package com.aionemu.gameserver.geoEngine.collision;

import java.util.Objects;

import com.aionemu.gameserver.geoEngine.math.Vector3f;
import com.aionemu.gameserver.geoEngine.scene.Geometry;

/**
 * @author Lost Academy Team & Durak
 */
public class CollisionResult implements Comparable<CollisionResult> {

	private final Vector3f contactPoint;
	private final float distance;
	private final Vector3f surfaceNormal;
	private Geometry geometry;

	public CollisionResult(Vector3f contactPoint, float distance) {
		this(contactPoint, distance, null);
	}

	/**
	 * @param surfaceNormal
	 *          unit normal of the triangle that was hit, pointing up (z >= 0), or null if unknown
	 */
	public CollisionResult(Vector3f contactPoint, float distance, Vector3f surfaceNormal) {
		this.contactPoint = contactPoint;
		this.distance = distance;
		this.surfaceNormal = surfaceNormal;
	}

	/**
	 * Unit normal of the triangle that was hit, pointing up, or null if unknown.
	 */
	public Vector3f getSurfaceNormal() {
		return surfaceNormal;
	}

	/**
	 * @return The upward unit normal of the triangle a, b, c.
	 */
	public static Vector3f upwardNormal(Vector3f a, Vector3f b, Vector3f c) {
		Vector3f normal = new Vector3f(b).subtractLocal(a).crossLocal(new Vector3f(c).subtractLocal(a)).normalizeLocal();
		return normal.getZ() < 0 ? normal.negateLocal() : normal;
	}

	@Override
	public int compareTo(CollisionResult other) {
		return Float.compare(distance, other.distance);
	}

	public void setGeometry(Geometry geom) {
		this.geometry = geom;
	}

	public Vector3f getContactPoint() {
		return contactPoint;
	}

	public Geometry getGeometry() {
		return geometry;
	}

	public float getDistance() {
		return distance;
	}

	@Override
	public boolean equals(Object obj) {
		if (!(obj instanceof CollisionResult)) {
			return false;
		}
		if (this == obj) {
			return true;
		}

		if (distance != ((CollisionResult) obj).distance || !contactPoint.equals(((CollisionResult) obj).contactPoint)) {
			return false;
		}
		return Objects.equals(geometry == null ? null : geometry.getName(), ((CollisionResult) obj).getGeometry() == null ? null : ((CollisionResult) obj).getGeometry().getName());
	}

	@Override
	public int hashCode() {
		return Objects.hash(contactPoint, distance, geometry);
	}
}
