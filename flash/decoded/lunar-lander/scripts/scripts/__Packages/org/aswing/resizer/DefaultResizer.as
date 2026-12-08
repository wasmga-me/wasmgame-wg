class org.aswing.resizer.DefaultResizer implements org.aswing.plaf.UIResource, org.aswing.resizer.Resizer
{
   var bottomLeftResizeMC;
   var bottomResizeMC;
   var bottomRightResizeMC;
   var boundsMC;
   var com;
   var enabled;
   var lastRepresentedBounds;
   var leftResizeMC;
   var listener;
   var resizeArrowColor;
   var resizeArrowDarkColor;
   var resizeArrowLightColor;
   var resizeArrowMC;
   var resizeDirectly;
   var resizeMC;
   var rightResizeMC;
   var startX;
   var startY;
   var topLeftResizeMC;
   var topResizeMC;
   var topRightResizeMC;
   static var RESIZE_MC_WIDTH = 4;
   function DefaultResizer()
   {
      this.enabled = true;
      this.resizeDirectly = false;
      this.startX = 0;
      this.startY = 0;
      this.resizeArrowColor = new org.aswing.ASColor(8421504);
      this.resizeArrowLightColor = new org.aswing.ASColor(13421772);
      this.resizeArrowDarkColor = new org.aswing.ASColor(0);
   }
   function setResizeArrowColor(c)
   {
      this.resizeArrowColor = c;
   }
   function setResizeArrowLightColor(c)
   {
      this.resizeArrowLightColor = c;
   }
   function setResizeArrowDarkColor(c)
   {
      this.resizeArrowDarkColor = c;
   }
   function setOwner(c)
   {
      this.com.removeEventListener(this.listener);
      this.com = c;
      this.listener = new Object();
      this.listener[org.aswing.Component.ON_PAINT] = org.aswing.util.Delegate.create(this,this.locate);
      this.listener[org.aswing.Component.ON_CREATED] = org.aswing.util.Delegate.create(this,this.__ownerCreated);
      this.com.addEventListener(this.listener);
      if(this.com.isDisplayable())
      {
         this.__ownerCreated();
      }
   }
   function __ownerCreated()
   {
      this.createResizeMCs();
   }
   function setResizeDirectly(r)
   {
      this.resizeDirectly = r;
   }
   function isResizeDirectly()
   {
      return this.resizeDirectly;
   }
   function setArrowRotation(r)
   {
      this.resizeArrowMC._rotation = r;
   }
   function hideArrow()
   {
      this.resizeArrowMC._visible = false;
   }
   function showArrowToMousePos()
   {
      this.resizeArrowMC._visible = true;
      this.resizeArrowMC._x = this.resizeArrowMC._parent._xmouse;
      this.resizeArrowMC._y = this.resizeArrowMC._parent._ymouse;
   }
   function startDragArrow()
   {
      this.resizeArrowMC.startDrag(true);
   }
   function stopDragArrow()
   {
      this.resizeArrowMC.stopDrag();
   }
   function startResize(strategy)
   {
      if(!this.resizeDirectly)
      {
         this.boundsMC._visible = true;
         this.representRect(this.com.getBounds());
      }
      this.startX = this.resizeMC._xmouse;
      this.startY = this.resizeMC._ymouse;
   }
   function resizing(strategy)
   {
      var _loc2_ = strategy.getBounds(this.com,this.resizeMC._xmouse - this.startX,this.resizeMC._ymouse - this.startY);
      if(this.resizeDirectly)
      {
         this.com.setBounds(_loc2_);
         this.com.validate();
         updateAfterEvent();
         this.startX = this.resizeMC._xmouse;
         this.startY = this.resizeMC._ymouse;
      }
      else
      {
         this.representRect(_loc2_);
      }
   }
   function finishResize(strategy)
   {
      if(!this.resizeDirectly)
      {
         this.com.setBounds(this.lastRepresentedBounds);
         this.boundsMC._visible = false;
         this.com.revalidate();
      }
   }
   function representRect(bounds)
   {
      var _loc8_;
      var _loc5_;
      var _loc3_;
      var _loc7_;
      var _loc4_;
      var _loc6_;
      if(!this.resizeDirectly)
      {
         _loc8_ = this.com.getLocation();
         _loc5_ = bounds.x - _loc8_.x;
         _loc3_ = bounds.y - _loc8_.y;
         _loc7_ = bounds.width;
         _loc4_ = bounds.height;
         _loc6_ = new org.aswing.graphics.Graphics(this.boundsMC);
         this.boundsMC.clear();
         _loc6_.drawRectangle(new org.aswing.graphics.Pen(this.resizeArrowLightColor),_loc5_ - 1,_loc3_ - 1,_loc7_ + 2,_loc4_ + 2);
         _loc6_.drawRectangle(new org.aswing.graphics.Pen(this.resizeArrowColor),_loc5_,_loc3_,_loc7_,_loc4_);
         _loc6_.drawRectangle(new org.aswing.graphics.Pen(this.resizeArrowDarkColor),_loc5_ + 1,_loc3_ + 1,_loc7_ - 2,_loc4_ - 2);
         this.lastRepresentedBounds = bounds;
      }
   }
   function createResizeMCs()
   {
      var _loc2_ = RESIZE_MC_WIDTH;
      var _loc5_ = org.aswing.ElementCreater.getInstance();
      this.resizeMC.removeMovieClip();
      this.resizeMC = this.com.createMovieClipOnRoot();
      this.resizeArrowMC = _loc5_.createMC(this.resizeMC,"resizeArrowMC");
      var _loc6_ = 1;
      var _loc7_ = [{x:(- _loc2_) * 2,y:0},{x:- _loc2_,y:- _loc2_},{x:- _loc2_,y:- _loc6_},{x:_loc2_,y:- _loc6_},{x:_loc2_,y:- _loc2_},{x:_loc2_ * 2,y:0},{x:_loc2_,y:_loc2_},{x:_loc2_,y:_loc6_},{x:- _loc2_,y:_loc6_},{x:- _loc2_,y:_loc2_}];
      var _loc3_;
      _loc3_ = new org.aswing.graphics.Graphics(this.resizeArrowMC);
      _loc3_.drawPolygon(new org.aswing.graphics.Pen(this.resizeArrowColor.getRGB(),4,40),_loc7_);
      _loc3_.fillPolygon(new org.aswing.graphics.SolidBrush(this.resizeArrowLightColor),_loc7_);
      _loc3_.drawPolygon(new org.aswing.graphics.Pen(this.resizeArrowDarkColor,1),_loc7_);
      this.resizeArrowMC._visible = false;
      this.boundsMC = _loc5_.createMC(this.resizeMC,"boundsMC");
      this.boundsMC._visible = false;
      this.topResizeMC = _loc5_.createMC(this.resizeMC,"topResizeMC");
      this.leftResizeMC = _loc5_.createMC(this.resizeMC,"leftResizeMC");
      this.rightResizeMC = _loc5_.createMC(this.resizeMC,"rightResizeMC");
      this.bottomResizeMC = _loc5_.createMC(this.resizeMC,"bottomResizeMC");
      this.topLeftResizeMC = _loc5_.createMC(this.resizeMC,"topLeftResizeMC");
      this.topRightResizeMC = _loc5_.createMC(this.resizeMC,"topRightResizeMC");
      this.bottomLeftResizeMC = _loc5_.createMC(this.resizeMC,"bottomLeftResizeMC");
      this.bottomRightResizeMC = _loc5_.createMC(this.resizeMC,"bottomRightResizeMC");
      org.aswing.resizer.DefaultResizeBarHandler.createHandler(this,this.topResizeMC,90,this.createResizeStrategy(0,-1));
      org.aswing.resizer.DefaultResizeBarHandler.createHandler(this,this.leftResizeMC,0,this.createResizeStrategy(-1,0));
      org.aswing.resizer.DefaultResizeBarHandler.createHandler(this,this.rightResizeMC,0,this.createResizeStrategy(1,0));
      org.aswing.resizer.DefaultResizeBarHandler.createHandler(this,this.bottomResizeMC,90,this.createResizeStrategy(0,1));
      org.aswing.resizer.DefaultResizeBarHandler.createHandler(this,this.topLeftResizeMC,45,this.createResizeStrategy(-1,-1));
      org.aswing.resizer.DefaultResizeBarHandler.createHandler(this,this.topRightResizeMC,-45,this.createResizeStrategy(1,-1));
      org.aswing.resizer.DefaultResizeBarHandler.createHandler(this,this.bottomLeftResizeMC,-45,this.createResizeStrategy(-1,1));
      org.aswing.resizer.DefaultResizeBarHandler.createHandler(this,this.bottomRightResizeMC,45,this.createResizeStrategy(1,1));
      var _loc4_ = new org.aswing.graphics.SolidBrush(new org.aswing.ASColor(0,0));
      _loc3_ = new org.aswing.graphics.Graphics(this.topResizeMC);
      _loc3_.fillRectangle(_loc4_,0,0,_loc2_,_loc2_);
      _loc3_ = new org.aswing.graphics.Graphics(this.leftResizeMC);
      _loc3_.fillRectangle(_loc4_,0,0,_loc2_,_loc2_);
      _loc3_ = new org.aswing.graphics.Graphics(this.rightResizeMC);
      _loc3_.fillRectangle(_loc4_,- _loc2_,0,_loc2_,_loc2_);
      _loc3_ = new org.aswing.graphics.Graphics(this.bottomResizeMC);
      _loc3_.fillRectangle(_loc4_,0,- _loc2_,_loc2_,_loc2_);
      _loc3_ = new org.aswing.graphics.Graphics(this.topLeftResizeMC);
      _loc3_.fillRectangle(_loc4_,0,0,_loc2_ * 2,_loc2_);
      _loc3_.fillRectangle(_loc4_,0,0,_loc2_,_loc2_ * 2);
      _loc3_ = new org.aswing.graphics.Graphics(this.topRightResizeMC);
      _loc3_.fillRectangle(_loc4_,(- _loc2_) * 2,0,_loc2_ * 2,_loc2_);
      _loc3_.fillRectangle(_loc4_,- _loc2_,0,_loc2_,_loc2_ * 2);
      _loc3_ = new org.aswing.graphics.Graphics(this.bottomLeftResizeMC);
      _loc3_.fillRectangle(_loc4_,0,- _loc2_,_loc2_ * 2,_loc2_);
      _loc3_.fillRectangle(_loc4_,0,(- _loc2_) * 2,_loc2_,_loc2_ * 2);
      _loc3_ = new org.aswing.graphics.Graphics(this.bottomRightResizeMC);
      _loc3_.fillRectangle(_loc4_,(- _loc2_) * 2,- _loc2_,_loc2_ * 2,_loc2_);
      _loc3_.fillRectangle(_loc4_,- _loc2_,(- _loc2_) * 2,_loc2_,_loc2_ * 2);
      this.resizeMC._visible = this.enabled;
   }
   function createResizeStrategy(wSign, hSign)
   {
      return new org.aswing.resizer.ResizeStrategyImp(wSign,hSign);
   }
   function setEnabled(e)
   {
      this.enabled = e;
      this.resizeMC._visible = this.enabled;
   }
   function isEnabled()
   {
      return this.enabled;
   }
   function destroy()
   {
      this.com.removeEventListener(this.listener);
      this.com = null;
      this.resizeMC.removeMovieClip();
      this.resizeMC = null;
   }
   function locate()
   {
      var _loc4_ = this.com.getWidth();
      var _loc3_ = this.com.getHeight();
      var _loc2_ = RESIZE_MC_WIDTH;
      this.topResizeMC._width = Math.max(0,_loc4_ - _loc2_ * 2);
      this.topResizeMC._x = _loc2_;
      this.topResizeMC._y = 0;
      this.leftResizeMC._height = Math.max(0,_loc3_ - _loc2_ * 2);
      this.leftResizeMC._x = 0;
      this.leftResizeMC._y = _loc2_;
      this.rightResizeMC._height = Math.max(0,_loc3_ - _loc2_ * 2);
      this.rightResizeMC._x = _loc4_;
      this.rightResizeMC._y = _loc2_;
      this.bottomResizeMC._width = Math.max(0,_loc4_ - _loc2_ * 2);
      this.bottomResizeMC._x = _loc2_;
      this.bottomResizeMC._y = _loc3_;
      this.topLeftResizeMC._x = 0;
      this.topLeftResizeMC._y = 0;
      this.topRightResizeMC._x = _loc4_;
      this.topRightResizeMC._y = 0;
      this.bottomLeftResizeMC._x = 0;
      this.bottomLeftResizeMC._y = _loc3_;
      this.bottomRightResizeMC._x = _loc4_;
      this.bottomRightResizeMC._y = _loc3_;
   }
}
