class org.aswing.plaf.basic.BasicFrameUI extends org.aswing.plaf.basic.BasicWindowUI
{
   var boundsMC;
   var frame;
   var frameListener;
   var mouseMoveListener;
   var resizeArrowColor;
   var resizeArrowDarkColor;
   var resizeArrowLightColor;
   var startPos;
   var titleBar;
   var titleBarListener;
   function BasicFrameUI()
   {
      super();
   }
   function installUI(c)
   {
      this.frame = org.aswing.JFrame(c);
      this.installDefaults();
      this.installComponents();
      this.installListeners();
   }
   function installDefaults()
   {
      super.installDefaults(this.frame);
      var _loc3_ = "Frame.";
      org.aswing.LookAndFeel.installColorsAndFont(this.frame,_loc3_ + "background",_loc3_ + "foreground",_loc3_ + "font");
      org.aswing.LookAndFeel.installBorder(this.frame,_loc3_ + "border");
      this.resizeArrowColor = org.aswing.UIManager.getColor("Frame.resizeArrow");
      this.resizeArrowLightColor = org.aswing.UIManager.getColor("Frame.resizeArrowLight");
      this.resizeArrowDarkColor = org.aswing.UIManager.getColor("Frame.resizeArrowDark");
   }
   function installComponents()
   {
      this.titleBar = this.createTitleBar();
      this.frame.insert(0,this.titleBar,org.aswing.WindowLayout.TITLE);
      var _loc2_;
      if(this.frame.getResizer() == null || this.frame.getResizer() instanceof org.aswing.plaf.UIResource)
      {
         _loc2_ = org.aswing.resizer.Resizer(org.aswing.UIManager.getInstance("Frame.resizer"));
         this.frame.setResizer(_loc2_);
      }
   }
   function installListeners()
   {
      var _loc2_ = new Object();
      _loc2_[org.aswing.Component.ON_PRESS] = org.aswing.util.Delegate.create(this,this.__onTitleBarPress);
      _loc2_[org.aswing.Component.ON_RELEASE] = org.aswing.util.Delegate.create(this,this.__onTitleBarRelease);
      _loc2_[org.aswing.Component.ON_RELEASEOUTSIDE] = _loc2_[org.aswing.Component.ON_RELEASE];
      _loc2_[org.aswing.Component.ON_CLICKED] = org.aswing.util.Delegate.create(this,this.__onTitleBarClick);
      this.titleBarListener = _loc2_;
      this.titleBar.addEventListener(this.titleBarListener);
      this.mouseMoveListener = new Object();
      this.mouseMoveListener.onMouseMove = org.aswing.util.Delegate.create(this,this.__onMouseMove);
      this.frameListener = new Object();
      this.frameListener[org.aswing.JFrame.ON_WINDOW_ACTIVATED] = org.aswing.util.Delegate.create(this.frame,this.frame.repaint);
      this.frameListener[org.aswing.JFrame.ON_WINDOW_DEACTIVATED] = this.frameListener[org.aswing.JFrame.ON_WINDOW_ACTIVATED];
      this.frame.addEventListener(this.frameListener);
   }
   function uninstallUI(c)
   {
      var _loc2_ = org.aswing.JFrame(c);
      this.uninstallDefaults();
      this.uninstallComponents();
      this.uninstallListeners();
      this.boundsMC.unloadMovie();
      this.boundsMC.removeMovieClip();
   }
   function uninstallDefaults()
   {
      org.aswing.LookAndFeel.uninstallBorder(this.frame);
   }
   function uninstallComponents()
   {
      this.titleBar.setUI(null);
      this.frame.remove(this.titleBar);
   }
   function uninstallListeners()
   {
      this.titleBar.removeEventListener(this.titleBarListener);
      this.frame.removeEventListener(this.frameListener);
      this.titleBarListener = null;
      this.frameListener = null;
   }
   function create(c)
   {
      super.create(c);
      this.boundsMC = this.frame.createMovieClipOnRoot("drag_mc");
   }
   function createTitleBar()
   {
      var _loc2_ = new org.aswing.plaf.basic.frame.FrameTitleBar(this.frame);
      _loc2_.updateUI();
      return _loc2_;
   }
   function isMaximizedFrame()
   {
      var _loc2_ = this.frame.getState();
      return (_loc2_ & org.aswing.JFrame.MAXIMIZED_HORIZ) == org.aswing.JFrame.MAXIMIZED_HORIZ || (_loc2_ & org.aswing.JFrame.MAXIMIZED_VERT) == org.aswing.JFrame.MAXIMIZED_VERT;
   }
   function __onTitleBarPress()
   {
      if(this.frame.isDragable() && !this.isMaximizedFrame())
      {
         if(this.frame.isDragDirectly())
         {
            this.frame.startDrag();
         }
         else
         {
            this.startPos = this.frame.getMousePosition();
            Mouse.addListener(this.mouseMoveListener);
         }
      }
   }
   function __onTitleBarRelease()
   {
      this.frame.stopDrag();
      Mouse.removeListener(this.mouseMoveListener);
      var _loc3_;
      var _loc2_;
      if(this.frame.isDragable() && !this.isMaximizedFrame())
      {
         _loc3_ = this.representMoveBounds();
         this.boundsMC.clear();
         this.boundsMC._visible = false;
         _loc2_ = this.frame.getLocation();
         _loc2_.move(_loc3_.x,_loc3_.y);
         _loc2_.x = Math.round(_loc2_.x);
         _loc2_.y = Math.round(_loc2_.y);
         this.frame.setLocation(_loc2_);
         this.frame.validate();
      }
   }
   function __onTitleBarClick(source, clickCount)
   {
      var _loc2_;
      if(clickCount == 2)
      {
         if(this.frame.isResizable())
         {
            _loc2_ = this.frame.getState();
            if(_loc2_ & org.aswing.JFrame.MAXIMIZED_HORIZ == org.aswing.JFrame.MAXIMIZED_HORIZ || _loc2_ & org.aswing.JFrame.MAXIMIZED_VERT == org.aswing.JFrame.MAXIMIZED_VERT || _loc2_ & org.aswing.JFrame.ICONIFIED == org.aswing.JFrame.ICONIFIED)
            {
               this.frame.setState(org.aswing.JFrame.NORMAL);
            }
            else
            {
               this.frame.setState(org.aswing.JFrame.MAXIMIZED);
            }
         }
      }
   }
   function representMoveBounds()
   {
      this.boundsMC._visible = true;
      var _loc12_ = this.frame.getMousePosition();
      var _loc2_ = this.frame.getBounds();
      _loc2_.x = _loc12_.x - this.startPos.x;
      _loc2_.y = _loc12_.y - this.startPos.y;
      var _loc3_ = this.titleBar.getHeight();
      var _loc4_ = this.frame.getMaximizedBounds();
      _loc4_.x -= this.frame.getX();
      _loc4_.y -= this.frame.getY();
      var _loc5_ = _loc4_.leftTop();
      var _loc11_ = _loc4_.rightTop();
      var _loc13_ = _loc4_.leftBottom();
      if(_loc2_.x < _loc5_.x - _loc2_.width + _loc3_)
      {
         _loc2_.x = _loc5_.x - _loc2_.width + _loc3_;
      }
      if(_loc2_.x > _loc11_.x - _loc3_)
      {
         _loc2_.x = _loc11_.x - _loc3_;
      }
      if(_loc2_.y < _loc5_.y)
      {
         _loc2_.y = _loc5_.y;
      }
      if(_loc2_.y > _loc13_.y - _loc3_)
      {
         _loc2_.y = _loc13_.y - _loc3_;
      }
      var _loc8_ = _loc2_.x;
      var _loc6_ = _loc2_.y;
      var _loc10_ = _loc2_.width;
      var _loc7_ = _loc2_.height;
      var _loc9_ = new org.aswing.graphics.Graphics(this.boundsMC);
      this.boundsMC.clear();
      _loc9_.drawRectangle(new org.aswing.graphics.Pen(this.resizeArrowLightColor,1),_loc8_ - 1,_loc6_ - 1,_loc10_ + 2,_loc7_ + 2);
      _loc9_.drawRectangle(new org.aswing.graphics.Pen(this.resizeArrowColor,1),_loc8_,_loc6_,_loc10_,_loc7_);
      _loc9_.drawRectangle(new org.aswing.graphics.Pen(this.resizeArrowDarkColor,1),_loc8_ + 1,_loc6_ + 1,_loc10_ - 2,_loc7_ - 2);
      updateAfterEvent();
      return _loc2_.leftTop();
   }
   function __onMouseMove()
   {
      this.representMoveBounds();
   }
}
