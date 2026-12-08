class org.aswing.graphics.Graphics
{
   var brush;
   var target_mc;
   function Graphics(target_mc)
   {
      this.target_mc = target_mc;
   }
   function setTarget(target_mc)
   {
      this.target_mc = target_mc;
   }
   function dispose()
   {
      this.target_mc = null;
   }
   function startPen(p)
   {
      p.setTo(this.target_mc);
   }
   function endPen()
   {
      this.target_mc.lineStyle();
      this.target_mc.moveTo(0,0);
   }
   function startBrush(b)
   {
      this.brush = b;
      b.beginFill(this.target_mc);
   }
   function endBrush()
   {
      this.brush.endFill(this.target_mc);
      this.target_mc.moveTo(0,0);
   }
   function clear()
   {
      if(this.target_mc != undefined)
      {
         this.target_mc.clear();
      }
   }
   function drawLine(p, x1, y1, x2, y2)
   {
      this.startPen(p);
      this.line(x1,y1,x2,y2);
      this.endPen();
   }
   function drawPolyline(p, points)
   {
      this.startPen(p);
      this.polyline(points);
      this.endPen();
   }
   function fillPolyline(b, points)
   {
      this.startBrush(b);
      this.polyline(points);
      this.endBrush();
   }
   function drawPolygon(p, points)
   {
      this.startPen(p);
      this.polygon(points);
      this.endPen();
   }
   function fillPolygon(b, points)
   {
      this.startBrush(b);
      this.polygon(points);
      this.endBrush();
   }
   function fillPolygonRing(b, points1, points2)
   {
      this.startBrush(b);
      this.polygon(points1);
      this.polygon(points2);
      this.endBrush();
   }
   function drawRectangle(pen, x, y, w, h)
   {
      this.startPen(pen);
      this.rectangle(x,y,w,h);
      this.endPen();
   }
   function fillRectangle(brush, x, y, width, height)
   {
      this.startBrush(brush);
      this.rectangle(x,y,width,height);
      this.endBrush();
   }
   function fillRectangleRing(brush, cx, cy, w1, h1, w2, h2)
   {
      this.startBrush(brush);
      this.rectangle(cx - w1 / 2,cy - h1 / 2,w1,h1);
      this.rectangle(cx - w2 / 2,cy - h2 / 2,w2,h2);
      this.endBrush();
   }
   function fillRectangleRingWithThickness(brush, x, y, w, h, t)
   {
      this.startBrush(brush);
      this.rectangle(x,y,w,h);
      this.rectangle(x + t,y + t,w - t * 2,h - t * 2);
      this.endBrush();
   }
   function drawCircle(p, cx, cy, radius)
   {
      this.startPen(p);
      this.circle(cx,cy,radius);
      this.endPen();
   }
   function fillCircle(b, cx, cy, radius)
   {
      this.startBrush(b);
      this.circle(cx,cy,radius);
      this.endBrush();
   }
   function fillCircleRing(b, cx, cy, r1, r2)
   {
      this.startBrush(b);
      this.circle(cx,cy,r1);
      this.circle(cx,cy,r2);
      this.endBrush();
   }
   function fillCircleRingWithThickness(b, cx, cy, r, t)
   {
      this.startBrush(b);
      this.circle(cx,cy,r);
      r -= t;
      this.circle(cx,cy,r);
      this.endBrush();
   }
   function drawEllipse(p, x, y, width, height)
   {
      this.startPen(p);
      this.ellipse(x,y,width,height);
      this.endPen();
   }
   function fillEllipse(b, x, y, width, height)
   {
      this.startBrush(b);
      this.ellipse(x,y,width,height);
      this.endBrush();
   }
   function fillEllipseRing(brush, cx, cy, w1, h1, w2, h2)
   {
      this.startBrush(brush);
      this.ellipse(cx - w1 / 2,cy - h1 / 2,w1,h1);
      this.ellipse(cx - w2 / 2,cy - h2 / 2,w2,h2);
      this.endBrush();
   }
   function fillEllipseRingWithThickness(brush, x, y, w, h, t)
   {
      this.startBrush(brush);
      this.ellipse(x,y,w,h);
      this.ellipse(x + t,y + t,w - t * 2,h - t * 2);
      this.endBrush();
   }
   function drawRoundRect(pen, x, y, width, height, radius, trR, blR, brR)
   {
      this.startPen(pen);
      this.roundRect(x,y,width,height,radius,trR,blR,brR);
      this.endPen();
   }
   function fillRoundRect(brush, x, y, width, height, radius, trR, blR, brR)
   {
      this.startBrush(brush);
      this.roundRect(x,y,width,height,radius,trR,blR,brR);
      this.endBrush();
   }
   function fillRoundRectRing(brush, cx, cy, w1, h1, r1, w2, h2, r2)
   {
      this.startBrush(brush);
      this.roundRect(cx - w1 / 2,cy - h1 / 2,w1,h1,r1);
      this.roundRect(cx - w2 / 2,cy - h2 / 2,w2,h2,r2);
      this.endBrush();
   }
   function fillRoundRectRingWithThickness(brush, x, y, w, h, r, t, ir)
   {
      this.startBrush(brush);
      this.roundRect(x,y,w,h,r);
      if(ir == undefined)
      {
         ir = r - t;
      }
      this.roundRect(x + t,y + t,w - t * 2,h - t * 2,ir);
      this.endBrush();
   }
   function beginFill(brush)
   {
      this.startBrush(brush);
   }
   function endFill()
   {
      this.endBrush();
      this.target_mc.moveTo(0,0);
   }
   function beginDraw(pen)
   {
      this.startPen(pen);
   }
   function endDraw()
   {
      this.endPen();
      this.target_mc.moveTo(0,0);
   }
   function moveTo(x, y)
   {
      this.target_mc.moveTo(x,y);
   }
   function curveTo(controlX, controlY, anchorX, anchorY)
   {
      this.target_mc.curveTo(controlX,controlY,anchorX,anchorY);
   }
   function lineTo(x, y)
   {
      this.target_mc.lineTo(x,y);
   }
   function line(x1, y1, x2, y2)
   {
      this.target_mc.moveTo(x1,y1);
      this.target_mc.lineTo(x2,y2);
   }
   function polygon(points)
   {
      if(points.length > 1)
      {
         this.polyline(points);
         this.target_mc.lineTo(points[0].x,points[0].y);
      }
   }
   function polyline(points)
   {
      var _loc2_;
      if(points.length > 1)
      {
         this.target_mc.moveTo(points[0].x,points[0].y);
         _loc2_ = 1;
         while(_loc2_ < points.length)
         {
            this.target_mc.lineTo(points[_loc2_].x,points[_loc2_].y);
            _loc2_ = _loc2_ + 1;
         }
      }
   }
   function rectangle(x, y, width, height)
   {
      this.target_mc.moveTo(x,y);
      this.target_mc.lineTo(x + width,y);
      this.target_mc.lineTo(x + width,y + height);
      this.target_mc.lineTo(x,y + height);
      this.target_mc.lineTo(x,y);
   }
   function ellipse(x, y, width, height)
   {
      var _loc9_ = 3.141592653589793;
      var _loc4_ = width / 2;
      var _loc5_ = height / 2;
      var _loc3_ = x + _loc4_;
      var _loc2_ = y + _loc5_;
      var _loc6_ = Math.tan(_loc9_ / 8);
      var _loc8_ = Math.cos(_loc9_ / 4);
      var _loc7_ = Math.sin(_loc9_ / 4);
      this.target_mc.moveTo(_loc4_ + _loc3_,0 + _loc2_);
      this.target_mc.curveTo(_loc4_ + _loc3_,_loc5_ * _loc6_ + _loc2_,_loc4_ * _loc8_ + _loc3_,_loc5_ * _loc7_ + _loc2_);
      this.target_mc.curveTo(_loc4_ * _loc6_ + _loc3_,_loc5_ + _loc2_,0 + _loc3_,_loc5_ + _loc2_);
      this.target_mc.curveTo((- _loc4_) * _loc6_ + _loc3_,_loc5_ + _loc2_,(- _loc4_) * _loc8_ + _loc3_,_loc5_ * _loc7_ + _loc2_);
      this.target_mc.curveTo(- _loc4_ + _loc3_,_loc5_ * _loc6_ + _loc2_,- _loc4_ + _loc3_,0 + _loc2_);
      this.target_mc.curveTo(- _loc4_ + _loc3_,(- _loc5_) * _loc6_ + _loc2_,(- _loc4_) * _loc8_ + _loc3_,(- _loc5_) * _loc7_ + _loc2_);
      this.target_mc.curveTo((- _loc4_) * _loc6_ + _loc3_,- _loc5_ + _loc2_,0 + _loc3_,- _loc5_ + _loc2_);
      this.target_mc.curveTo(_loc4_ * _loc6_ + _loc3_,- _loc5_ + _loc2_,_loc4_ * _loc8_ + _loc3_,(- _loc5_) * _loc7_ + _loc2_);
      this.target_mc.curveTo(_loc4_ + _loc3_,(- _loc5_) * _loc6_ + _loc2_,_loc4_ + _loc3_,0 + _loc2_);
   }
   function circle(cx, cy, r)
   {
      this.ellipse(cx - r,cy - r,r * 2,r * 2);
   }
   function roundRect(x, y, width, height, radius, trR, blR, brR)
   {
      var _loc9_ = radius;
      if(trR == undefined)
      {
         trR = radius;
      }
      if(blR == undefined)
      {
         blR = radius;
      }
      if(brR == undefined)
      {
         brR = radius;
      }
      this.target_mc.moveTo(x + blR,y + height);
      this.target_mc.lineTo(x + width - brR,y + height);
      this.target_mc.curveTo(x + width,y + height,x + width,y + height - blR);
      this.target_mc.lineTo(x + width,y + trR);
      this.target_mc.curveTo(x + width,y,x + width - trR,y);
      this.target_mc.lineTo(x + _loc9_,y);
      this.target_mc.curveTo(x,y,x,y + _loc9_);
      this.target_mc.lineTo(x,y + height - blR);
      this.target_mc.curveTo(x,y + height,x + blR,y + height);
   }
   function wedge(radius, x, y, angle, rot)
   {
      this.target_mc.moveTo(0,0);
      this.target_mc.lineTo(radius,0);
      var _loc10_ = Math.floor(angle / 30);
      var _loc11_ = angle - _loc10_ * 30;
      var _loc6_ = 0.268;
      var _loc4_;
      var _loc5_;
      var _loc8_;
      var _loc7_;
      var _loc9_ = 0;
      var _loc2_ = 0;
      while(_loc2_ < _loc10_)
      {
         _loc4_ = radius * Math.cos((_loc2_ + 1) * 30 * 0.017453292519943295);
         _loc5_ = radius * Math.sin((_loc2_ + 1) * 30 * 0.017453292519943295);
         _loc8_ = _loc4_ + radius * _loc6_ * Math.cos(((_loc2_ + 1) * 30 - 90) * 0.017453292519943295);
         _loc7_ = _loc5_ + radius * _loc6_ * Math.sin(((_loc2_ + 1) * 30 - 90) * 0.017453292519943295);
         this.target_mc.curveTo(_loc8_,_loc7_,_loc4_,_loc5_);
         _loc9_ = _loc2_ + 1;
         _loc2_ = _loc2_ + 1;
      }
      if(_loc11_ > 0)
      {
         _loc6_ = Math.tan(_loc11_ / 2 * 0.017453292519943295);
         _loc4_ = radius * Math.cos((_loc9_ * 30 + _loc11_) * 0.017453292519943295);
         _loc5_ = radius * Math.sin((_loc9_ * 30 + _loc11_) * 0.017453292519943295);
         _loc8_ = _loc4_ + radius * _loc6_ * Math.cos((_loc9_ * 30 + _loc11_ - 90) * 0.017453292519943295);
         _loc7_ = _loc5_ + radius * _loc6_ * Math.sin((_loc9_ * 30 + _loc11_ - 90) * 0.017453292519943295);
         this.target_mc.curveTo(_loc8_,_loc7_,_loc4_,_loc5_);
      }
      this.target_mc.lineTo(0,0);
      this.target_mc._rotation = rot;
      this.target_mc._x = x;
      this.target_mc._y = y;
   }
}
