class org.aswing.plaf.basic.BasicScrollBarUI extends org.aswing.plaf.ScrollBarUI implements org.aswing.LayoutManager
{
   var adjusterListener;
   var arrowLightColor;
   var arrowShadowColor;
   var blockListener;
   var decrButton;
   var decrButtonListener;
   var downIcon;
   var incrButton;
   var incrButtonListener;
   var isDragging;
   var keyListener;
   var leftIcon;
   var minimumThumbLength;
   var mouseListener;
   var offset;
   var rightIcon;
   var scrollBarWidth;
   var scrollContinueDestination;
   var scrollIncrement;
   var scrollTimer;
   var scrollbar;
   var thumMC;
   var thumbColor;
   var thumbDarkShadowColor;
   var thumbHighlightColor;
   var thumbLightHighlightColor;
   var thumbLightShadowColor;
   var thumbRect;
   var upIcon;
   static var scrollSpeedThrottle = 60;
   static var initialScrollSpeedThrottle = 500;
   function BasicScrollBarUI()
   {
      super();
      this.scrollBarWidth = 16;
      this.minimumThumbLength = 9;
      this.thumbRect = new org.aswing.geom.Rectangle();
      this.isDragging = false;
      this.offset = 0;
      this.scrollIncrement = 0;
      this.scrollTimer = new org.aswing.util.Timer(scrollSpeedThrottle);
      this.scrollTimer.setInitialDelay(initialScrollSpeedThrottle);
      this.scrollTimer.addActionListener(this.__scrollTimerPerformed,this);
   }
   function installUI(c)
   {
      this.scrollbar = org.aswing.JScrollBar(c);
      this.installDefaults();
      this.installComponents();
      this.installListeners();
   }
   function uninstallUI(c)
   {
      this.scrollbar = org.aswing.JScrollBar(c);
      this.uninstallDefaults();
      this.uninstallComponents();
      this.uninstallListeners();
      this.removeMCs(c);
      this.scrollTimer.stop();
   }
   function installDefaults()
   {
      this.configureScrollBarColors();
      this.scrollbar.setLayout(this);
      org.aswing.LookAndFeel.installBasicProperties(this.scrollbar,"ScrollBar.");
      org.aswing.LookAndFeel.installBorder(this.scrollbar,"ScrollBar.border");
   }
   function configureScrollBarColors()
   {
      org.aswing.LookAndFeel.installColorsAndFont(this.scrollbar,"ScrollBar.background","ScrollBar.foreground","ScrollBar.font");
      this.thumbHighlightColor = org.aswing.UIManager.getColor("ScrollBar.thumbHighlight");
      this.thumbLightHighlightColor = org.aswing.UIManager.getColor("ScrollBar.thumbLightHighlight");
      this.thumbLightShadowColor = org.aswing.UIManager.getColor("ScrollBar.thumbShadow");
      this.thumbDarkShadowColor = org.aswing.UIManager.getColor("ScrollBar.thumbDarkShadow");
      this.thumbColor = org.aswing.UIManager.getColor("ScrollBar.thumb");
      this.arrowShadowColor = org.aswing.UIManager.getColor("ScrollBar.arrowShadowColor");
      this.arrowLightColor = org.aswing.UIManager.getColor("ScrollBar.arrowLightColor");
   }
   function createArrowIcon(direction)
   {
      var _loc2_ = new org.aswing.plaf.basic.icon.ArrowIcon(direction,this.scrollBarWidth / 2,this.thumbColor,this.arrowLightColor,this.arrowShadowColor,this.thumbHighlightColor);
      return _loc2_;
   }
   function createIcons()
   {
      this.leftIcon = this.createArrowIcon(3.141592653589793);
      this.rightIcon = this.createArrowIcon(0);
      this.upIcon = this.createArrowIcon(-1.5707963267948966);
      this.downIcon = this.createArrowIcon(1.5707963267948966);
   }
   function createArrowButton()
   {
      var _loc1_ = new org.aswing.JButton();
      return _loc1_;
   }
   function setButtonIcons()
   {
      if(this.isVertical())
      {
         this.incrButton.setIcon(this.downIcon);
         this.decrButton.setIcon(this.upIcon);
      }
      else
      {
         this.incrButton.setIcon(this.rightIcon);
         this.decrButton.setIcon(this.leftIcon);
      }
   }
   function uninstallDefaults()
   {
      org.aswing.LookAndFeel.uninstallBorder(this.scrollbar);
      this.scrollbar.setLayout(null);
   }
   function installComponents()
   {
      this.createIcons();
      this.incrButton = this.createArrowButton();
      this.decrButton = this.createArrowButton();
      this.setButtonIcons();
      this.incrButton.setFocusable(false);
      this.decrButton.setFocusable(false);
      this.scrollbar.append(this.incrButton);
      this.scrollbar.append(this.decrButton);
      this.scrollbar.setEnabled(this.scrollbar.isEnabled());
   }
   function uninstallComponents()
   {
      this.scrollbar.remove(this.incrButton);
      this.scrollbar.remove(this.decrButton);
   }
   function installListeners()
   {
      this.adjusterListener = this.scrollbar.addAdjustmentListener(this.__adjustChanged,this);
      this.incrButtonListener = new Object();
      this.incrButtonListener[org.aswing.Component.ON_PRESS] = org.aswing.util.Delegate.create(this,this.__incrButtonPress);
      this.incrButtonListener[org.aswing.Component.ON_RELEASE] = org.aswing.util.Delegate.create(this,this.__incrButtonReleased);
      this.incrButtonListener[org.aswing.Component.ON_RELEASEOUTSIDE] = this.incrButtonListener[org.aswing.Component.ON_RELEASE];
      this.incrButton.addEventListener(this.incrButtonListener);
      this.decrButtonListener = new Object();
      this.decrButtonListener[org.aswing.Component.ON_PRESS] = org.aswing.util.Delegate.create(this,this.__decrButtonPress);
      this.decrButtonListener[org.aswing.Component.ON_RELEASE] = org.aswing.util.Delegate.create(this,this.__decrButtonReleased);
      this.decrButtonListener[org.aswing.Component.ON_RELEASEOUTSIDE] = this.decrButtonListener[org.aswing.Component.ON_RELEASE];
      this.decrButton.addEventListener(this.decrButtonListener);
      this.blockListener = new Object();
      this.blockListener[org.aswing.Component.ON_PRESS] = org.aswing.util.Delegate.create(this,this.__trackPress);
      this.blockListener[org.aswing.Component.ON_RELEASE] = org.aswing.util.Delegate.create(this,this.__trackReleased);
      this.blockListener[org.aswing.Component.ON_RELEASEOUTSIDE] = this.blockListener[org.aswing.Component.ON_RELEASE];
      this.scrollbar.addEventListener(this.blockListener);
      this.keyListener = this.scrollbar.addEventListener(org.aswing.Component.ON_KEY_DOWN,this.__onKeyDown,this);
      this.mouseListener = this.scrollbar.addEventListener(org.aswing.Component.ON_MOUSE_WHEEL,this.__onMouseWheel,this);
   }
   function uninstallListeners()
   {
      this.scrollbar.removeEventListener(this.adjusterListener);
      this.scrollbar.removeEventListener(this.incrButtonListener);
      this.scrollbar.removeEventListener(this.decrButtonListener);
      this.scrollbar.removeEventListener(this.blockListener);
      this.scrollbar.removeEventListener(this.keyListener);
      this.scrollbar.removeEventListener(this.mouseListener);
   }
   function createButtonListener()
   {
      var _loc1_ = new Object();
      return _loc1_;
   }
   function removeMCs(c)
   {
      this.thumMC.removeMovieClip();
   }
   function create(c)
   {
      this.thumMC = c.createMovieClip("ui");
      this.thumMC.onPress = org.aswing.util.Delegate.create(this,this.__startDragThumb);
      this.thumMC.onRelease = this.thumMC.onReleaseOutside = org.aswing.util.Delegate.create(this,this.__stopDragThumb);
      this.thumbRect.setRect(0,0,0,0);
   }
   function isVertical()
   {
      return this.scrollbar.getOrientation() == org.aswing.JScrollBar.VERTICAL;
   }
   function getThumbRect()
   {
      return new org.aswing.geom.Rectangle(this.thumbRect);
   }
   function __onKeyDown()
   {
      if(!this.scrollbar.isEnabled())
      {
         return undefined;
      }
      var _loc2_ = Key.getCode();
      if(_loc2_ == 38 || _loc2_ == 37)
      {
         this.scrollByIncrement(- this.scrollbar.getUnitIncrement());
      }
      else if(_loc2_ == 40 || _loc2_ == 39)
      {
         this.scrollByIncrement(this.scrollbar.getUnitIncrement());
      }
      else if(_loc2_ == 33)
      {
         this.scrollByIncrement(- this.scrollbar.getBlockIncrement());
      }
      else if(_loc2_ == 34)
      {
         this.scrollByIncrement(this.scrollbar.getBlockIncrement());
      }
      else if(_loc2_ == 36)
      {
         this.scrollbar.setValue(this.scrollbar.getMinimum());
      }
      else if(_loc2_ == 35)
      {
         this.scrollbar.setValue(this.scrollbar.getMaximum() - this.scrollbar.getVisibleAmount());
      }
   }
   function __onMouseWheel(source, delta)
   {
      if(!this.scrollbar.isEnabled())
      {
         return undefined;
      }
      this.scrollByIncrement((- delta) * this.scrollbar.getUnitIncrement());
   }
   function __scrollTimerPerformed()
   {
      var _loc3_ = this.scrollbar.getValue() + this.scrollIncrement;
      var _loc2_ = false;
      if(this.scrollIncrement > 0)
      {
         if(_loc3_ >= this.scrollContinueDestination)
         {
            _loc2_ = true;
         }
      }
      else if(_loc3_ <= this.scrollContinueDestination)
      {
         _loc2_ = true;
      }
      if(_loc2_)
      {
         this.scrollbar.setValue(this.scrollContinueDestination);
         this.scrollTimer.stop();
      }
      else
      {
         this.scrollByIncrement(this.scrollIncrement);
      }
   }
   function __adjustChanged()
   {
      if(!this.isDragging)
      {
         this.paintAndLocateThumb(this.scrollbar.getPaintBounds());
      }
   }
   function __incrButtonPress()
   {
      this.scrollbar.requestFocus();
      this.scrollIncrement = this.scrollbar.getUnitIncrement();
      this.scrollByIncrement(this.scrollIncrement);
      this.scrollContinueDestination = this.scrollbar.getMaximum() - this.scrollbar.getVisibleAmount();
      this.scrollTimer.restart();
   }
   function __incrButtonReleased()
   {
      this.scrollTimer.stop();
   }
   function __decrButtonPress()
   {
      this.scrollbar.requestFocus();
      this.scrollIncrement = - this.scrollbar.getUnitIncrement();
      this.scrollByIncrement(this.scrollIncrement);
      this.scrollContinueDestination = this.scrollbar.getMinimum();
      this.scrollTimer.restart();
   }
   function __decrButtonReleased()
   {
      this.scrollTimer.stop();
   }
   function __trackPress()
   {
      var _loc4_ = this.scrollbar.getMousePosition();
      var _loc3_ = false;
      var _loc2_ = this.getThumbRect();
      var _loc5_;
      if(this.isVertical())
      {
         _loc5_ = _loc4_.y;
         _loc4_.y -= _loc2_.height / 2;
         if(_loc5_ < _loc2_.y)
         {
            _loc3_ = true;
         }
         else if(_loc5_ > _loc2_.y + _loc2_.height)
         {
            _loc3_ = true;
         }
      }
      else
      {
         _loc5_ = _loc4_.x;
         _loc4_.x -= _loc2_.width / 2;
         if(_loc5_ < _loc2_.x)
         {
            _loc3_ = true;
         }
         else if(_loc5_ > _loc2_.x + _loc2_.width)
         {
            _loc3_ = true;
         }
      }
      if(_loc3_)
      {
         this.scrollContinueDestination = this.getValueWithPosition(_loc4_);
         if(this.scrollContinueDestination > this.scrollbar.getValue())
         {
            this.scrollIncrement = this.scrollbar.getBlockIncrement();
         }
         else
         {
            this.scrollIncrement = - this.scrollbar.getBlockIncrement();
         }
         this.scrollByIncrement(this.scrollIncrement);
         this.scrollTimer.restart();
      }
   }
   function __trackReleased()
   {
      this.scrollTimer.stop();
   }
   function scrollByIncrement(increment)
   {
      this.scrollbar.setValue(this.scrollbar.getValue() + increment);
   }
   function __startDragThumb()
   {
      this.scrollbar.supplyOnPress();
      if(!this.scrollbar.isEnabled())
      {
         return undefined;
      }
      this.scrollbar.setValueIsAdjusting(true);
      var _loc2_ = this.scrollbar.getMousePosition();
      var _loc5_ = _loc2_.x;
      var _loc4_ = _loc2_.y;
      var _loc3_ = this.getThumbRect();
      if(this.isVertical())
      {
         this.offset = _loc4_ - _loc3_.y;
      }
      else
      {
         this.offset = _loc5_ - _loc3_.x;
      }
      this.isDragging = true;
      this.__startHandleDrag();
      this.paintThumb(this.thumMC,this.thumbRect.getSize(),this.isDragging);
   }
   function __stopDragThumb()
   {
      if(!this.scrollbar.isEnabled())
      {
         return undefined;
      }
      if(this.isDragging)
      {
         this.scrollThumbToCurrentMousePosition();
      }
      this.offset = 0;
      this.scrollbar.setValueIsAdjusting(false);
      this.isDragging = false;
      this.__stopHandleDrag();
      this.paintThumb(this.thumMC,this.thumbRect.getSize(),this.isDragging);
   }
   function __startHandleDrag()
   {
      this.thumMC.onMouseMove = org.aswing.util.Delegate.create(this,this.__onMoveThumb);
   }
   function __stopHandleDrag()
   {
      this.thumMC.onMouseMove = undefined;
      delete this.thumMC.onMouseMove;
   }
   function __onMoveThumb()
   {
      if(!this.scrollbar.isEnabled())
      {
         return undefined;
      }
      this.scrollThumbToCurrentMousePosition();
   }
   function scrollThumbToCurrentMousePosition()
   {
      var _loc6_ = this.scrollbar.getMousePosition();
      var _loc8_ = _loc6_.x;
      var _loc7_ = _loc6_.y;
      var _loc2_ = this.getThumbRect();
      var _loc4_;
      var _loc5_;
      var _loc3_;
      if(this.isVertical())
      {
         _loc4_ = this.decrButton.getY() + this.decrButton.getHeight();
         _loc5_ = this.incrButton.getY() - _loc2_.height;
         _loc3_ = Math.min(_loc5_,Math.max(_loc4_,_loc7_ - this.offset));
         this.setThumbRect(_loc2_.x,_loc3_,_loc2_.width,_loc2_.height);
      }
      else
      {
         _loc4_ = this.decrButton.getX() + this.decrButton.getWidth();
         _loc5_ = this.incrButton.getX() - _loc2_.width;
         _loc3_ = Math.min(_loc5_,Math.max(_loc4_,_loc8_ - this.offset));
         this.setThumbRect(_loc3_,_loc2_.y,_loc2_.width,_loc2_.height);
      }
      var _loc9_ = this.getValueWithThumbMaxMinPos(_loc4_,_loc5_,_loc3_);
      this.scrollbar.setValue(_loc9_);
      updateAfterEvent();
   }
   function getValueWithPosition(point)
   {
      var _loc7_ = point.x;
      var _loc6_ = point.y;
      var _loc3_ = this.getThumbRect();
      var _loc4_;
      var _loc5_;
      var _loc2_;
      if(this.isVertical())
      {
         _loc4_ = this.decrButton.getY() + this.decrButton.getHeight();
         _loc5_ = this.incrButton.getY() - _loc3_.height;
         _loc2_ = _loc6_;
      }
      else
      {
         _loc4_ = this.decrButton.getX() + this.decrButton.getWidth();
         _loc5_ = this.incrButton.getX() - _loc3_.width;
         _loc2_ = _loc7_;
      }
      return this.getValueWithThumbMaxMinPos(_loc4_,_loc5_,_loc2_);
   }
   function getValueWithThumbMaxMinPos(thumbMin, thumbMax, thumbPos)
   {
      var _loc2_ = this.scrollbar.getModel();
      var _loc3_;
      var _loc8_;
      var _loc6_;
      var _loc5_;
      var _loc7_;
      var _loc4_;
      if(thumbPos >= thumbMax)
      {
         _loc3_ = _loc2_.getMaximum() - _loc2_.getExtent();
      }
      else
      {
         _loc8_ = _loc2_.getMaximum() - _loc2_.getExtent();
         _loc6_ = _loc8_ - _loc2_.getMinimum();
         _loc5_ = thumbPos - thumbMin;
         _loc7_ = thumbMax - thumbMin;
         _loc4_ = _loc5_ / _loc7_ * _loc6_;
         _loc3_ = _loc4_ + _loc2_.getMinimum();
      }
      return _loc3_;
   }
   function paint(c, g, b)
   {
      super.paint(c,g,b);
      this.paintAndLocateThumb(b);
   }
   function paintAndLocateThumb(b)
   {
      if(!this.scrollbar.isEnabled())
      {
         if(this.isVertical())
         {
            if(this.incrButton.isEnabled())
            {
               trace("Logic Wrong : Scrollbar range is not enabled, but its button enabled ");
            }
         }
         this.thumMC._visible = false;
         return undefined;
      }
      this.thumMC._visible = true;
      var _loc8_ = this.scrollbar.getMinimum();
      var _loc5_ = this.scrollbar.getVisibleAmount();
      var _loc2_ = this.scrollbar.getMaximum() - _loc8_;
      var _loc9_ = this.scrollbar.getValue();
      if(_loc2_ <= 0)
      {
         if(_loc2_ < 0)
         {
            trace("Logic Wrong : Scrollbar range = " + _loc2_ + ", max=" + this.scrollbar.getMaximum() + ", min=" + _loc8_);
         }
         this.thumMC._visible = false;
         return undefined;
      }
      var _loc4_;
      var _loc3_;
      if(this.isVertical())
      {
         _loc4_ = b.height - this.incrButton.getHeight() - this.decrButton.getHeight();
         _loc3_ = Math.floor(_loc4_ * (_loc5_ / _loc2_));
      }
      else
      {
         _loc4_ = b.width - this.incrButton.getWidth() - this.decrButton.getWidth();
         _loc3_ = Math.floor(_loc4_ * (_loc5_ / _loc2_));
      }
      if(_loc4_ <= this.minimumThumbLength)
      {
         this.thumMC._visible = false;
         return undefined;
      }
      _loc3_ = Math.max(_loc3_,this.minimumThumbLength);
      var _loc10_ = _loc4_ - _loc3_;
      var _loc7_;
      if(_loc2_ - _loc5_ == 0)
      {
         _loc7_ = 0;
      }
      else
      {
         _loc7_ = Math.round(_loc10_ * ((_loc9_ - _loc8_) / (_loc2_ - _loc5_)));
      }
      if(this.isVertical())
      {
         this.setThumbRect(b.x,_loc7_ + b.y + this.decrButton.getHeight(),this.scrollBarWidth,_loc3_);
      }
      else
      {
         this.setThumbRect(_loc7_ + b.x + this.decrButton.getWidth(),b.y,_loc3_,this.scrollBarWidth);
      }
   }
   function setThumbRect(x, y, w, h)
   {
      if(!org.aswing.util.MCUtils.isMovieClipExist(this.thumMC))
      {
         return undefined;
      }
      var _loc3_ = this.thumbRect.width;
      var _loc2_ = this.thumbRect.height;
      this.thumbRect.setRect(x,y,w,h);
      if(w != _loc3_ || h != _loc2_)
      {
         this.paintThumb(this.thumMC,this.thumbRect.getSize(),this.isDragging);
      }
      this.thumMC._x = x;
      this.thumMC._y = y;
   }
   function paintThumb(thumMC, size, isPressed)
   {
      var _loc7_ = size.width;
      var _loc6_ = size.height;
      thumMC.clear();
      var _loc2_ = new org.aswing.graphics.Graphics(thumMC);
      var _loc8_ = new org.aswing.graphics.SolidBrush(this.thumbDarkShadowColor);
      _loc2_.fillRectangle(_loc8_,0,0,_loc7_,_loc6_);
      _loc8_.setASColor(this.thumbColor);
      _loc2_.fillRectangle(_loc8_,1,1,_loc7_ - 2,_loc6_ - 2);
      var _loc3_ = new org.aswing.graphics.Pen(this.thumbDarkShadowColor,0);
      var _loc4_;
      var _loc5_;
      if(this.isVertical())
      {
         _loc4_ = _loc6_ / 2;
         _loc2_.drawLine(_loc3_,3,_loc4_,_loc7_ - 3,_loc4_);
         _loc2_.drawLine(_loc3_,3,_loc4_ + 2,_loc7_ - 3,_loc4_ + 2);
         _loc2_.drawLine(_loc3_,3,_loc4_ - 2,_loc7_ - 3,_loc4_ - 2);
      }
      else
      {
         _loc5_ = _loc7_ / 2;
         _loc2_.drawLine(_loc3_,_loc5_,3,_loc5_,_loc6_ - 3);
         _loc2_.drawLine(_loc3_,_loc5_ + 2,3,_loc5_ + 2,_loc6_ - 3);
         _loc2_.drawLine(_loc3_,_loc5_ - 2,3,_loc5_ - 2,_loc6_ - 3);
      }
   }
   function getPreferredSize(c)
   {
      return this.preferredLayoutSize(org.aswing.Container(c));
   }
   function getMaximumSize(c)
   {
      return this.maximumLayoutSize(org.aswing.Container(c));
   }
   function getMinimumSize(c)
   {
      return this.getPreferredSize(c);
   }
   function layoutVScrollbar(sb)
   {
      var _loc2_ = sb.getPaintBounds();
      var _loc3_ = this.scrollBarWidth;
      this.decrButton.setBounds(_loc2_.x,_loc2_.y,_loc3_,_loc3_);
      this.incrButton.setBounds(_loc2_.x,_loc2_.y + _loc2_.height - _loc3_,_loc3_,_loc3_);
   }
   function layoutHScrollbar(sb)
   {
      var _loc2_ = sb.getPaintBounds();
      var _loc3_ = this.scrollBarWidth;
      this.decrButton.setBounds(_loc2_.x,_loc2_.y,_loc3_,_loc3_);
      this.incrButton.setBounds(_loc2_.x + _loc2_.width - _loc3_,_loc2_.y,_loc3_,_loc3_);
   }
   function layoutContainer(target)
   {
      if(this.isDragging)
      {
         return undefined;
      }
      if(target == this.scrollbar)
      {
         this.setButtonIcons();
         if(this.isVertical())
         {
            this.layoutVScrollbar(this.scrollbar);
         }
         else
         {
            this.layoutHScrollbar(this.scrollbar);
         }
      }
      else
      {
         trace("BasicScrollBarUI just can be JScrollBar\'s Layout : " + target);
      }
   }
   function preferredLayoutSize(target)
   {
      var _loc3_;
      var _loc2_;
      if(target == this.scrollbar)
      {
         if(this.isVertical())
         {
            _loc3_ = this.scrollBarWidth;
            _loc2_ = this.scrollBarWidth * 2;
         }
         else
         {
            _loc3_ = this.scrollBarWidth * 2;
            _loc2_ = this.scrollBarWidth;
         }
         return this.scrollbar.getInsets().getOutsideSize(new org.aswing.geom.Dimension(_loc3_,_loc2_));
      }
      trace("BasicScrollBarUI just can be JScrollBar\'s Layout : " + target);
      throw new Error("BasicScrollBarUI just can be JScrollBar\'s Layout : " + target);
   }
   function maximumLayoutSize(target)
   {
      var _loc3_;
      var _loc2_;
      if(target == this.scrollbar)
      {
         if(this.isVertical())
         {
            _loc3_ = this.scrollBarWidth;
            _loc2_ = 1.7976931348623157e+308;
         }
         else
         {
            _loc3_ = 1.7976931348623157e+308;
            _loc2_ = this.scrollBarWidth;
         }
         return this.scrollbar.getInsets().getOutsideSize(new org.aswing.geom.Dimension(_loc3_,_loc2_));
      }
      trace("BasicScrollBarUI just can be JScrollBar\'s Layout : " + target);
      throw new Error("BasicScrollBarUI just can be JScrollBar\'s Layout : " + target);
   }
   function minimumLayoutSize(target)
   {
      return this.preferredLayoutSize(target);
   }
   function getLayoutAlignmentX(target)
   {
      return 0;
   }
   function getLayoutAlignmentY(target)
   {
      return 0;
   }
   function addLayoutComponent(comp, constraints)
   {
   }
   function removeLayoutComponent(comp)
   {
   }
   function invalidateLayout(target)
   {
   }
}
