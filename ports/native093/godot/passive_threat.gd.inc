			if part in [9,12] and gap<0.72:
				var passive:float=clampf((0.72-gap)/0.50,0.0,1.0)
				if passive>best_score:
					best_score=passive;best={"point":near,"local":t.affine_inverse()*near,"index":entry["index"],"node":node,"look":near,"velocity":surface_vel,"time":100.0,"gap":gap,"head":part==12,"closing":maxf(0.0,closing),"score":passive,"mass":entry["mass"],"moving":entry["moving"],"speed":surface_vel.length(),"part":part,"half":h,"source_center":t.origin}
