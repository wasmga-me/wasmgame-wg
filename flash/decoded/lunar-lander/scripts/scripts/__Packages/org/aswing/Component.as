class org.aswing.Component extends org.aswing.EventDispatcher
{
   var _lastClickPoint;
   var alignmentX;
   var alignmentY;
   var alpha;
   var antiBlurring;
   var awmlID;
   var awmlIndex;
   var awmlNamespace;
   var background;
   var border;
   var bounds;
   var cachePreferSizes;
   var cachedMaximumSize;
   var cachedMinimumSize;
   var cachedPreferredSize;
   var clickCount;
   var clientProperty;
   var clipBounds;
   var clipMasked;
   var clip_mc;
   var constraints;
   var createEventObj;
   var dispatchEvent;
   var displayable;
   var dragAcceptableInitiator;
   var dragEnabled;
   var dropTrigger;
   var enabled;
   var focusTraversalKeys;
   var focusable;
   var font;
   var fontValidated;
   var foreground;
   var id;
   var lastClickTime;
   var maximumSize;
   var minimumSize;
   var name;
   var opaque;
   var parent;
   var preferredSize;
   var root_mc;
   var target_mc;
   var toolTipText;
   var triggerEnabled;
   var trigger_mc;
   var ui;
   var uiProperties;
   var useHandCursor;
   var valid;
   var visible;
   static var keyListener;
   static var mouseListener;
   static var pressingComponent;
   static var pressingPoint;
   static var ON_CREATED = "onCreated";
   static var ON_DESTROY = "onDestroy";
   static var ON_PAINT = "onPaint";
   static var ON_SHOWN = "onShown";
   static var ON_HIDDEN = "onHidden";
   static var ON_MOVED = "onMoved";
   static var ON_RESIZED = "onResized";
   static var ON_DRAG_RECOGNIZED = "onDragRecognized";
   static var ON_DRAG_ENTER = "onDragEnter";
   static var ON_DRAG_OVERRING = "onDragOverring";
   static var ON_DRAG_EXIT = "onDragExit";
   static var ON_DRAG_DROP = "onDragDrop";
   static var ON_STATE_CHANGED = "onStateChanged";
   static var ON_PRESS = "onPress";
   static var ON_RELEASE = "onRelease";
   static var ON_RELEASEOUTSIDE = "onReleaseOutSide";
   static var ON_ROLLOVER = "onRollOver";
   static var ON_ROLLOUT = "onRollOut";
   static var ON_DRAGOVER = "onDragOver";
   static var ON_DRAGOUT = "onDragOut";
   static var ON_CLICKED = "onClicked";
   static var ON_FOCUS_GAINED = "onFocusGained";
   static var ON_FOCUS_LOST = "onFocusLost";
   static var ON_KEY_DOWN = "onKeyDown";
   static var ON_KEY_UP = "onKeyUp";
   static var ON_MOUSE_WHEEL = "onMouseWheel";
   static var MAX_CLICK_INTERVAL = 400;
   static var PATH_TO_OWNER_COMPONENT = "_aswing_p_t_o_c_";
   static var idCounter = 0;
   static var defaultAntiBlurring = true;
   static var defaultCashePresSizes = true;
   static var FOCUS_MC_NAME = "asw_focus_des_mc";
   function Component()
   {
      super();
      this.setName("Component");
      this.bounds = new org.aswing.geom.Rectangle(0,0,0,0);
      this.clipBounds = null;
      this.enabled = true;
      this.visible = true;
      this.clipMasked = true;
      this.displayable = false;
      this.valid = false;
      this.alpha = 100;
      this.useHandCursor = false;
      this.triggerEnabled = true;
      this.alignmentX = 0;
      this.alignmentY = 0;
      this.lastClickTime = 0;
      this.clickCount = 0;
      this.focusTraversalKeys = null;
      this.fontValidated = false;
      this.toolTipText = null;
      this.dragEnabled = false;
      this.dropTrigger = false;
      this.antiBlurring = null;
      this.cachePreferSizes = null;
      if(idCounter < org.aswing.util.MathUtils.STRING_REPRESENTABLE_MAX)
      {
         this.id = idCounter + "";
         idCounter++;
      }
      else
      {
         this.id = new Object();
      }
      initSingletonListeners();
      this.uiProperties = new Object();
      this.uiProperties.opaque = false;
      this.uiProperties.focusable = true;
      this.opaque = undefined;
      this.focusable = undefined;
      this.border = undefined;
      this.font = org.aswing.plaf.ASFontUIResource.createResourceFont(org.aswing.ASFont.getASFont());
      this.background = org.aswing.plaf.ASColorUIResource.createResourceColor(org.aswing.ASColor.WHITE);
      this.foreground = org.aswing.plaf.ASColorUIResource.createResourceColor(org.aswing.ASColor.BLACK);
   }
   static function get creater()
   {
      return org.aswing.ElementCreater.getInstance();
   }
   static function initSingletonListeners()
   {
      if(keyListener == undefined)
      {
         keyListener = {onKeyDown:org.aswing.util.Delegate.create(org.aswing.Component,____onKeyDown__),onKeyUp:org.aswing.util.Delegate.create(org.aswing.Component,____onKeyUp__)};
         Key.addListener(keyListener);
      }
      if(mouseListener == undefined)
      {
         mouseListener = {onMouseWheel:org.aswing.util.Delegate.create(org.aswing.Component,____onMouseWheel__),onMouseMove:org.aswing.util.Delegate.create(org.aswing.Component,____onMouseMove__),onMouseUp:org.aswing.util.Delegate.create(org.aswing.Component,____onMouseUp__)};
         Mouse.addListener(mouseListener);
      }
   }
   static function ____onMouseWheel__(delta)
   {
      var _loc1_ = org.aswing.FocusManager.getCurrentManager().getFocusOwner();
      if(_loc1_.isShowing())
      {
         _loc1_.fireMouseWheelEvent(delta);
      }
   }
   static function ____onMouseMove__()
   {
      var _loc2_;
      var _loc1_;
      if(pressingComponent != null && pressingPoint != null)
      {
         _loc2_ = pressingComponent.getMousePosition();
         if(_loc2_.distance(pressingPoint) > 1)
         {
            _loc1_ = pressingComponent;
            while(_loc1_ != null && !_loc1_.isDragEnabled())
            {
               _loc1_ = _loc1_.getParent();
            }
            if(_loc1_ != null)
            {
               _loc1_.fireDragRecognizedEvent(pressingComponent);
            }
            pressingComponent = null;
            pressingPoint = null;
         }
      }
   }
   static function ____onMouseUp__()
   {
      pressingPoint = null;
      pressingComponent = null;
   }
   static function ____onKeyDown__()
   {
      var _loc1_;
      if(org.aswing.FocusManager.isTraversalEnabled())
      {
         _loc1_ = org.aswing.FocusManager.getCurrentManager().getFocusOwner();
         if(_loc1_.isShowing())
         {
            _loc1_.fireKeyDownEvent();
         }
      }
   }
   static function ____onKeyUp__()
   {
      var _loc1_;
      if(org.aswing.FocusManager.isTraversalEnabled())
      {
         _loc1_ = org.aswing.FocusManager.getCurrentManager().getFocusOwner();
         if(_loc1_.isShowing())
         {
            _loc1_.fireKeyUpEvent();
         }
      }
   }
   function getID()
   {
      return this.id;
   }
   function setAwmlID(id)
   {
      this.awmlID = id;
   }
   function getAwmlID()
   {
      return this.awmlID;
   }
   function setAwmlNamespace(namespace)
   {
      this.awmlNamespace = namespace;
   }
   function getAwmlNamespace()
   {
      return this.awmlNamespace;
   }
   function setAwmlIndex(index)
   {
      this.awmlIndex = index;
   }
   function getAwmlIndex()
   {
      return this.awmlIndex;
   }
   function getUIClassID()
   {
      return "ComponentUI";
   }
   function setName(name)
   {
      this.name = name;
   }
   function getName()
   {
      return this.name;
   }
   function updateUI()
   {
   }
   function setUI(newUI)
   {
      if(this.ui != null)
      {
         this.ui.uninstallUI(this);
      }
      this.ui = newUI;
      if(this.ui != null)
      {
         this.ui.installUI(this);
         if(this.isDisplayable())
         {
            this.ui.create(this);
         }
      }
      this.revalidate();
      this.repaint();
   }
   function getDefaultBasicUIClass()
   {
      return null;
   }
   function setUIProperty(name, value)
   {
      this.uiProperties[name] = value;
   }
   function getUIProperty(name)
   {
      return this.uiProperties[name];
   }
   static function setDefaultAntiBlurring(b)
   {
      defaultAntiBlurring = b;
   }
   static function isDefaultAntiBlurring()
   {
      return defaultAntiBlurring;
   }
   function setAntiBlurring(b)
   {
      if(this.antiBlurring != b)
      {
         this.antiBlurring = b;
         this.revalidate();
         this.repaint();
      }
   }
   function isAntiBlurring()
   {
      return this.antiBlurring == null ? isDefaultAntiBlurring() : this.antiBlurring;
   }
   function print(printJob, printArea, options)
   {
      var _loc2_ = this.root_mc + "";
      if(printArea == null)
      {
         printArea = {xMin:0,xMax:this.getWidth(),yMin:0,yMax:this.getHeight()};
      }
      return printJob.addPage(_loc2_,printArea,options);
   }
   function addTo(parent)
   {
      this.parent = parent;
      this.root_mc = parent.createChildMC(this.name);
      if(this.root_mc != undefined)
      {
         this.root_mc[PATH_TO_OWNER_COMPONENT] = this;
         this.root_mc._x = this.bounds.x;
         this.root_mc._y = this.bounds.y;
         this.create();
         this.initialize();
         this.displayable = true;
         org.aswing.ASWingUtils.addDisplayableComponent(this);
         this.repaint();
         this.revalidate();
         this.dispatchEvent(this.createEventObj(ON_CREATED));
      }
   }
   function removeFromContainer()
   {
      if(this.parent != null)
      {
         this.parent.remove(this);
         this.parent = null;
      }
      else
      {
         this.destroy();
      }
   }
   function destroy()
   {
      var _loc2_;
      if(this.root_mc != null)
      {
         _loc2_ = this.root_mc._parent;
         this.root_mc.unloadMovie();
         this.root_mc.removeMovieClip();
         delete _loc2_[this.root_mc._name];
         this.root_mc = null;
         this.displayable = false;
         this.dispatchEvent(this.createEventObj(ON_DESTROY));
      }
      org.aswing.ASWingUtils.removeDisplayableComponent(this);
   }
   function getParent()
   {
      return this.parent;
   }
   function initActive()
   {
      var _loc2_ = this.trigger_mc;
      if(_loc2_ != null)
      {
         _loc2_.onRollOver = org.aswing.util.Delegate.create(this,this.____onRollOver);
         _loc2_.onRollOut = org.aswing.util.Delegate.create(this,this.____onRollOut);
         _loc2_.onPress = org.aswing.util.Delegate.create(this,this.____onPress);
         _loc2_.onRelease = org.aswing.util.Delegate.create(this,this.____onRelease);
         _loc2_.onReleaseOutside = org.aswing.util.Delegate.create(this,this.____onReleaseOutside);
         _loc2_.onDragOver = org.aswing.util.Delegate.create(this,this.____onDragOver);
         _loc2_.onDragOut = org.aswing.util.Delegate.create(this,this.____onDragOut);
         _loc2_.enabled = this.enabled;
      }
      _loc2_._visible = this.triggerEnabled;
      _loc2_.useHandCursor = this.useHandCursor;
   }
   function setBorder(b)
   {
      if(this.border !== b)
      {
         this.uninstallBorderWhenNextPaint(this.border);
         this.border = b;
         this.repaint();
         this.revalidate();
      }
   }
   function getBorder()
   {
      return this.border;
   }
   function getInsets()
   {
      if(this.border == null)
      {
         return new org.aswing.Insets();
      }
      return this.border.getBorderInsets(this,this.getSize().getBounds());
   }
   function create()
   {
      this.trigger_mc = creater.createMC(this.root_mc,"trigger_mc");
      this.target_mc = creater.createMC(this.root_mc,"target_mc");
      this.clip_mc = creater.createMC(this.root_mc,"clip_mc");
      this.ui.create(this);
   }
   function initialize()
   {
      var _loc2_ = new org.aswing.graphics.Graphics(this.trigger_mc);
      _loc2_.fillRectangle(new org.aswing.graphics.SolidBrush(0,0),0,0,1,1);
      _loc2_ = new org.aswing.graphics.Graphics(this.clip_mc);
      _loc2_.fillRectangle(new org.aswing.graphics.SolidBrush(0,100),0,0,1,1);
      this.target_mc.setMask(this.clip_mc);
      this.initActive();
      this.setEnabled(this.enabled);
      this.setClipMasked(this.clipMasked);
      this.root_mc._visible = this.isVisible();
      this.root_mc._alpha = this.getAlpha();
   }
   function paint(b)
   {
      this.target_mc.clear();
      var _loc2_ = new org.aswing.graphics.Graphics(this.target_mc);
      this.ui.paint(this,_loc2_,b);
      if(this.border != null)
      {
         this.border.paintBorder(this,_loc2_,this.getInsets().getOutsideBounds(b));
      }
      this.dispatchEvent(this.createEventObj(ON_PAINT));
   }
   function getGraphics()
   {
      return new org.aswing.graphics.Graphics(this.target_mc);
   }
   function getFocusGraphics()
   {
      var _loc2_ = this.getFocusMC();
      if(_loc2_ == undefined)
      {
         _loc2_ = creater.createMCWithName(this.root_mc,FOCUS_MC_NAME);
      }
      _loc2_.clear();
      return new org.aswing.graphics.Graphics(_loc2_);
   }
   function clearFocusGraphicsByUI()
   {
      this.ui.clearFocus(this);
   }
   function clearFocusGraphics()
   {
      this.getFocusMC().removeMovieClip();
   }
   function getFocusMC()
   {
      return this.root_mc[FOCUS_MC_NAME];
   }
   function repaint()
   {
      org.aswing.RepaintManager.getInstance().addRepaintComponent(this);
   }
   function getPaintBounds()
   {
      return this.getInsets().getInsideBounds(this.getPaintBoundsInRoot());
   }
   function paintImmediately()
   {
      var _loc2_;
      if(this.isDisplayable() && this.isVisible())
      {
         _loc2_ = this.getPaintBoundsInRoot();
         this.layoutClipAndTrigger(_loc2_);
         this.paint(this.getInsets().getInsideBounds(_loc2_));
      }
   }
   function layoutClipAndTrigger(paintBounds)
   {
      if(paintBounds == undefined)
      {
         paintBounds = this.getPaintBoundsInRoot();
      }
      else
      {
         paintBounds = paintBounds.clone();
      }
      if(this.clipBounds != null)
      {
         paintBounds.x = Math.max(paintBounds.x,this.clipBounds.x);
         paintBounds.y = Math.max(paintBounds.y,this.clipBounds.y);
         paintBounds.width = Math.min(paintBounds.width,this.clipBounds.width);
         paintBounds.height = Math.min(paintBounds.height,this.clipBounds.height);
      }
      this.clip_mc._x = paintBounds.x;
      this.clip_mc._y = paintBounds.y;
      this.clip_mc._width = Math.min(this.getWidth(),paintBounds.width);
      this.clip_mc._height = Math.min(this.getHeight(),paintBounds.height);
      this.trigger_mc._x = paintBounds.x;
      this.trigger_mc._y = paintBounds.y;
      this.trigger_mc._width = this.clip_mc._width;
      this.trigger_mc._height = this.clip_mc._height;
   }
   function setClipBounds(x, y, width, height)
   {
      var _loc2_ = false;
      var _loc3_;
      if(x == null && this.clipBounds != null)
      {
         this.clipBounds = null;
         _loc2_ = true;
      }
      else
      {
         _loc3_ = new org.aswing.geom.Rectangle(x,y,width,height);
         if(!_loc3_.equals(this.clipBounds))
         {
            this.clipBounds = _loc3_;
            _loc2_ = true;
         }
      }
      if(_loc2_)
      {
         this.layoutClipAndTrigger();
      }
   }
   function getClipBounds()
   {
      if(this.clipBounds == null)
      {
         return null;
      }
      return this.clipBounds.clone();
   }
   function setClipSize(width, height)
   {
      var _loc2_ = new org.aswing.geom.Dimension(width,height);
      this.clip_mc._width = Math.min(this.getWidth(),_loc2_.width);
      this.clip_mc._height = Math.min(this.getHeight(),_loc2_.height);
   }
   function getPaintBoundsInRoot()
   {
      var _loc5_ = this.getMinimumSize();
      var _loc4_ = this.getMaximumSize();
      var _loc3_ = this.getSize();
      var _loc2_ = new org.aswing.geom.Rectangle(0,0,_loc3_.width,_loc3_.height);
      if(_loc3_.width > _loc4_.width)
      {
         _loc2_.width = _loc4_.width;
         _loc2_.x = (_loc3_.width - _loc2_.width) * this.getAlignmentX();
      }
      if(_loc3_.height > _loc4_.height)
      {
         _loc2_.height = _loc4_.height;
         _loc2_.y = (_loc3_.height - _loc2_.height) * this.getAlignmentY();
      }
      if(_loc2_.width < _loc5_.width)
      {
         _loc2_.width = _loc5_.width;
      }
      if(_loc2_.height < _loc5_.height)
      {
         _loc2_.height = _loc5_.height;
      }
      if(this.isAntiBlurring())
      {
         org.aswing.util.MathUtils.roundRectangle(_loc2_);
      }
      return _loc2_;
   }
   function size()
   {
      this.repaint();
      this.invalidate();
   }
   function revalidate()
   {
      this.invalidate();
      org.aswing.RepaintManager.getInstance().addInvalidComponent(this);
   }
   function revalidateIfNecessary()
   {
      org.aswing.RepaintManager.getInstance().addInvalidComponent(this);
   }
   function invalidate()
   {
      this.valid = false;
      this.cachedMaximumSize = null;
      this.cachedMinimumSize = null;
      this.cachedPreferredSize = null;
      if(this.parent != null && this.parent.isValid())
      {
         this.parent.invalidate();
      }
   }
   function validate()
   {
      if(!this.valid)
      {
         this.doLayout();
         this.valid = true;
      }
   }
   function isValidateRoot()
   {
      return false;
   }
   function isValid()
   {
      return this.valid;
   }
   function doLayout()
   {
      if(this.isDisplayable())
      {
         this.validateLocation();
         this.root_mc._visible = this.visible;
      }
   }
   function setClipMasked(m)
   {
      this.clipMasked = m;
      this.clip_mc._visible = this.clipMasked;
      if(this.clipMasked)
      {
         this.target_mc.setMask(this.clip_mc);
      }
      else
      {
         this.target_mc.setMask(null);
      }
   }
   function isClipMasked()
   {
      return this.clipMasked;
   }
   function setVisible(v)
   {
      if(v != this.visible)
      {
         this.visible = v;
         if(v)
         {
            this.dispatchEvent(this.createEventObj(ON_SHOWN));
         }
         else
         {
            this.dispatchEvent(this.createEventObj(ON_HIDDEN));
         }
         if(this.visible)
         {
            this.repaint();
         }
         this.revalidate();
      }
   }
   function isVisible()
   {
      return this.visible;
   }
   function isDisplayable()
   {
      if(this.displayable && !org.aswing.util.MCUtils.isMovieClipExist(this.root_mc))
      {
         trace("/w/ " + this + " Logic Error, root_mc is not exist but the component is still displayable, you forgot call destroy method!");
         return false;
      }
      return this.displayable;
   }
   function setFont(newFont)
   {
      if(this.font != newFont)
      {
         this.font = newFont;
         this.setFontValidated(false);
         this.repaint();
         this.revalidate();
      }
   }
   function isFontValidated()
   {
      return this.fontValidated;
   }
   function setFontValidated(b)
   {
      this.fontValidated = b;
   }
   function getFont()
   {
      if(this.font != null)
      {
         return this.font;
      }
      return this.parent == null ? this.font : this.parent.getFont();
   }
   function setBackground(c)
   {
      if(this.background != c)
      {
         this.background = c;
         this.repaint();
      }
   }
   function getBackground()
   {
      if(this.background != null)
      {
         return this.background;
      }
      return this.parent == null ? this.background : this.parent.getBackground();
   }
   function setForeground(c)
   {
      if(this.foreground != c)
      {
         this.foreground = c;
         this.repaint();
      }
   }
   function getForeground()
   {
      if(this.foreground != null)
      {
         return this.foreground;
      }
      return this.parent == null ? this.foreground : this.parent.getForeground();
   }
   function setOpaque(b)
   {
      if(this.opaque != b)
      {
         this.opaque = b;
         this.repaint();
      }
   }
   function isOpaque()
   {
      if(this.opaque === undefined)
      {
         return this.uiProperties.opaque == true;
      }
      return this.opaque;
   }
   function setAlpha(alpha)
   {
      this.alpha = alpha;
      this.root_mc._alpha = alpha;
   }
   function getAlpha()
   {
      return this.alpha;
   }
   function setBounds()
   {
      var _loc3_ = new org.aswing.geom.Rectangle(arguments[0],arguments[1],arguments[2],arguments[3]);
      this.setLocation(_loc3_.x,_loc3_.y);
      this.setSize(_loc3_.width,_loc3_.height);
   }
   function setBoundsImmediately()
   {
      var _loc3_ = new org.aswing.geom.Rectangle(arguments[0],arguments[1],arguments[2],arguments[3]);
      if(_loc3_.width != this.bounds.width || _loc3_.height != this.bounds.height)
      {
         this.setLocation(_loc3_.x,_loc3_.y);
         this.setSize(_loc3_.width,_loc3_.height);
      }
      else
      {
         this.setLocationImmediately(_loc3_.x,_loc3_.y);
      }
   }
   function getBounds(b)
   {
      if(b != undefined)
      {
         b.setRect(this.bounds);
         return b;
      }
      return new org.aswing.geom.Rectangle(this.bounds.x,this.bounds.y,this.bounds.width,this.bounds.height);
   }
   function setLocation()
   {
      var _loc3_ = new org.aswing.geom.Point(arguments[0],arguments[1]);
      var _loc4_ = new org.aswing.geom.Point(this.bounds.x,this.bounds.y);
      if(!_loc3_.equals(_loc4_))
      {
         this.bounds.setLocation(_loc3_);
         this.dispatchEvent(this.createEventObj(ON_MOVED,_loc4_,_loc3_));
         this.invalidate();
      }
   }
   function setLocationImmediately()
   {
      var _loc3_ = new org.aswing.geom.Point(arguments[0],arguments[1]);
      var _loc4_ = new org.aswing.geom.Point(this.bounds.x,this.bounds.y);
      if(!_loc3_.equals(_loc4_))
      {
         this.bounds.setLocation(_loc3_);
         this.dispatchEvent(this.createEventObj(ON_MOVED,_loc4_,_loc3_));
         this.validateLocation();
      }
   }
   function validateLocation()
   {
      if(this.isDisplayable())
      {
         if(this.isAntiBlurring())
         {
            if(this.getParent() instanceof org.aswing.MCPanel)
            {
               org.aswing.util.MCUtils.pixelSnapMovieClip(this.root_mc,this.bounds.x,this.bounds.y);
            }
            else
            {
               this.root_mc._x = Math.round(this.bounds.x);
               this.root_mc._y = Math.round(this.bounds.y);
            }
         }
         else
         {
            this.root_mc._x = this.bounds.x;
            this.root_mc._y = this.bounds.y;
         }
      }
   }
   function setGlobalLocation()
   {
      var _loc3_ = new org.aswing.geom.Point(arguments[0],arguments[1]);
      this.root_mc._parent.globalToLocal(_loc3_);
      if(this.root_mc._parent == null)
      {
         trace("root_mc._parent == null : " + this);
      }
      this.setLocation(_loc3_);
   }
   function setGlobalLocationImmediately()
   {
      var _loc3_ = new org.aswing.geom.Point(arguments[0],arguments[1]);
      this.root_mc._parent.globalToLocal(_loc3_);
      if(this.root_mc._parent == null)
      {
         trace("root_mc._parent == null : " + this);
      }
      this.setLocationImmediately(_loc3_);
   }
   function getLocation(p)
   {
      if(p != undefined)
      {
         p.setLocation(this.bounds.x,this.bounds.y);
         return p;
      }
      return new org.aswing.geom.Point(this.bounds.x,this.bounds.y);
   }
   function getGlobalLocation(p)
   {
      var _loc2_ = new org.aswing.geom.Point(this.bounds.x,this.bounds.y);
      this.root_mc._parent.localToGlobal(_loc2_);
      if(p != undefined)
      {
         p.setLocation(_loc2_);
         return p;
      }
      return _loc2_;
   }
   function setSize()
   {
      var _loc3_ = new org.aswing.geom.Dimension(arguments[0],arguments[1]);
      _loc3_.width = Math.max(0,_loc3_.width);
      _loc3_.height = Math.max(0,_loc3_.height);
      var _loc4_ = new org.aswing.geom.Dimension(this.bounds.width,this.bounds.height);
      if(!_loc3_.equals(_loc4_))
      {
         this.bounds.setSize(_loc3_);
         this.size();
         this.dispatchEvent(this.createEventObj(ON_RESIZED,_loc4_,_loc3_));
      }
   }
   function getSize(s)
   {
      if(s != undefined)
      {
         s.setSize(this.bounds.width,this.bounds.height);
         return s;
      }
      return new org.aswing.geom.Dimension(this.bounds.width,this.bounds.height);
   }
   function setWidth(width)
   {
      this.setSize(width,this.getHeight());
   }
   function setHeight(height)
   {
      this.setSize(this.getWidth(),height);
   }
   function getWidth()
   {
      return this.bounds.width;
   }
   function getHeight()
   {
      return this.bounds.height;
   }
   function setX(x)
   {
      this.setLocation(x,this.getY());
   }
   function setY(y)
   {
      this.setLocation(this.getX(),y);
   }
   function getX()
   {
      return this.bounds.x;
   }
   function getY()
   {
      return this.bounds.y;
   }
   function setToolTipText(t)
   {
      this.toolTipText = t;
      if(t == null)
      {
         org.aswing.overflow.JSharedToolTip.getSharedInstance().unregisterComponent(this);
      }
      else
      {
         org.aswing.overflow.JSharedToolTip.getSharedInstance().registerComponent(this);
      }
   }
   function getToolTipText()
   {
      return this.toolTipText;
   }
   function setAlignmentX(ax)
   {
      if(this.alignmentX != ax)
      {
         this.alignmentX = ax;
         this.repaint();
      }
   }
   function setAlignmentY(ay)
   {
      if(this.alignmentY != ay)
      {
         this.alignmentY = ay;
         this.repaint();
      }
   }
   function getAlignmentX()
   {
      return this.alignmentX;
   }
   function getAlignmentY()
   {
      return this.alignmentY;
   }
   function getClientProperty(key)
   {
      return this.clientProperty["get"](key);
   }
   function putClientProperty(key, value)
   {
      if(this.clientProperty == undefined)
      {
         this.clientProperty = new org.aswing.util.HashMap();
      }
      this.clientProperty.put(key,value);
   }
   function countMinimumSize()
   {
      if(this.ui != null)
      {
         return this.ui.getMinimumSize(this);
      }
      return this.getInsets().getOutsideSize(new org.aswing.geom.Dimension(0,0));
   }
   function countMaximumSize()
   {
      if(this.ui != null)
      {
         return this.ui.getMaximumSize(this);
      }
      return new org.aswing.geom.Dimension(1.7976931348623157e+308,1.7976931348623157e+308);
   }
   function countPreferredSize()
   {
      if(this.ui != null)
      {
         return this.ui.getPreferredSize(this);
      }
      return this.getSize();
   }
   static function setDefaultCachePreferSizes(b)
   {
      defaultCashePresSizes = b;
   }
   static function isDefaultCachePreferSizes()
   {
      return defaultCashePresSizes;
   }
   function setCachePreferSizes(b)
   {
      this.cachePreferSizes = b;
      if(!this.isCachePreferSizes())
      {
         this.cachedMaximumSize = null;
         this.cachedMinimumSize = null;
         this.cachedPreferredSize = null;
      }
   }
   function isCachePreferSizes()
   {
      return this.cachePreferSizes == null ? isDefaultCachePreferSizes() : this.cachePreferSizes;
   }
   function getMinimumSize()
   {
      if(this.minimumSize != null)
      {
         return this.minimumSize.clone();
      }
      if(this.isCachePreferSizes() && this.cachedMinimumSize != null)
      {
         return this.cachedMinimumSize.clone();
      }
      if(this.isCachePreferSizes())
      {
         this.cachedMinimumSize = this.countMinimumSize();
         return this.cachedMinimumSize.clone();
      }
      return this.countMinimumSize();
   }
   function getMaximumSize()
   {
      if(this.maximumSize != null)
      {
         return this.maximumSize.clone();
      }
      if(this.isCachePreferSizes() && this.cachedMaximumSize != null)
      {
         return this.cachedMaximumSize.clone();
      }
      if(this.isCachePreferSizes())
      {
         this.cachedMaximumSize = this.countMaximumSize();
         return this.cachedMaximumSize.clone();
      }
      return this.countMaximumSize();
   }
   function getPreferredSize()
   {
      if(this.preferredSize != null)
      {
         return this.preferredSize.clone();
      }
      if(this.isCachePreferSizes() && this.cachedPreferredSize != null)
      {
         return this.cachedPreferredSize.clone();
      }
      if(this.isCachePreferSizes())
      {
         this.cachedPreferredSize = this.countPreferredSize();
         return this.cachedPreferredSize.clone();
      }
      return this.countPreferredSize();
   }
   function setMinimumSize()
   {
      if(arguments[0] == null)
      {
         this.minimumSize = null;
      }
      else if(arguments[1] != null)
      {
         this.minimumSize = new org.aswing.geom.Dimension(arguments[0],arguments[1]);
      }
      else
      {
         this.minimumSize = new org.aswing.geom.Dimension(arguments[0].width,arguments[0].height);
      }
   }
   function setMaximumSize()
   {
      if(arguments[0] == null)
      {
         this.maximumSize = null;
      }
      else if(arguments[1] != null)
      {
         this.maximumSize = new org.aswing.geom.Dimension(arguments[0],arguments[1]);
      }
      else
      {
         this.maximumSize = new org.aswing.geom.Dimension(arguments[0].width,arguments[0].height);
      }
   }
   function setPreferredSize()
   {
      if(arguments[0] == null)
      {
         this.preferredSize = null;
      }
      else if(arguments[1] != null)
      {
         this.preferredSize = new org.aswing.geom.Dimension(arguments[0],arguments[1]);
      }
      else
      {
         this.preferredSize = new org.aswing.geom.Dimension(arguments[0].width,arguments[0].height);
      }
   }
   function getPreferredWidth()
   {
      return this.getPreferredSize().width;
   }
   function setPreferredWidth(preferredWidth)
   {
      this.setPreferredSize(preferredWidth,this.getPreferredHeight());
   }
   function getPreferredHeight()
   {
      return this.getPreferredSize().height;
   }
   function setPreferredHeight(preferredHeight)
   {
      this.setPreferredSize(this.getPreferredWidth(),preferredHeight);
   }
   function getMaximumWidth()
   {
      return this.getMaximumSize().width;
   }
   function setMaximumWidth(maximumWidth)
   {
      this.setMaximumSize(maximumWidth,this.getMaximumHeight());
   }
   function getMaximumHeight()
   {
      return this.getMaximumSize().height;
   }
   function setMaximumHeight(maximumHeight)
   {
      this.setMaximumSize(this.getMaximumWidth(),maximumHeight);
   }
   function getMinimumWidth()
   {
      return this.getMinimumSize().width;
   }
   function setMinimumWidth(minimumWidth)
   {
      this.setMinimumSize(minimumWidth,this.getMinimumHeight());
   }
   function getMinimumHeight()
   {
      return this.getMinimumSize().height;
   }
   function setMinimumHeight(minimumHeight)
   {
      this.setMinimumSize(this.getMinimumWidth(),minimumHeight);
   }
   function setEnabled(b)
   {
      this.trigger_mc.enabled = b;
      if(this.enabled != b)
      {
         this.enabled = b;
         this.repaint();
      }
   }
   function isEnabled()
   {
      return this.enabled;
   }
   function setTriggerEnabled(b)
   {
      this.triggerEnabled = b;
      this.trigger_mc._visible = b;
   }
   function isTriggerEnabled()
   {
      return this.triggerEnabled;
   }
   function setUseHandCursor(b)
   {
      this.useHandCursor = b;
      this.trigger_mc.useHandCursor = b;
   }
   function isUseHandCursor()
   {
      return this.useHandCursor;
   }
   function setDragEnabled(b)
   {
      this.dragEnabled = b;
   }
   function isDragEnabled()
   {
      return this.dragEnabled;
   }
   function setDropTrigger(b)
   {
      this.dropTrigger = b;
   }
   function isDropTrigger()
   {
      return this.dropTrigger;
   }
   function createMovieClipOnRoot(nameStart, depth)
   {
      return creater.createMC(this.root_mc,nameStart,depth);
   }
   function createMovieClip(nameStart, depth)
   {
      return creater.createMC(this.target_mc,nameStart,depth);
   }
   function attachMovieClip(linkage, nameStart, depth)
   {
      return creater.attachMC(this.target_mc,linkage,nameStart,depth);
   }
   function createTextField(nameStart, depth)
   {
      return creater.createTF(this.target_mc,nameStart,depth);
   }
   function getRootAncestorMovieClip()
   {
      var _loc2_ = this.root_mc;
      var _loc3_ = org.aswing.ASWingUtils.getRootMovieClip();
      while(_loc2_._parent != null && _loc2_ != _loc3_)
      {
         _loc2_ = _loc2_._parent;
      }
      return _loc2_;
   }
   function getComponentRootAncestorMovieClip()
   {
      var _loc3_ = org.aswing.ASWingUtils.getAncestorComponent(this);
      var _loc2_ = _loc3_.root_mc;
      return _loc2_;
   }
   function getDepth()
   {
      return this.root_mc.getDepth();
   }
   function swapDepths(target)
   {
      this.root_mc.swapDepths(target);
   }
   function bringToTopDepth()
   {
      org.aswing.util.DepthManager.bringToTop(this.root_mc);
   }
   function bringToBottomDepth()
   {
      org.aswing.util.DepthManager.bringToBottom(this.root_mc);
   }
   function hitTest(x, y, shapeFlag)
   {
      return this.clip_mc.hitTest(x,y,shapeFlag);
   }
   function hitTestMouse()
   {
      var _loc3_ = _level0;
      if(!org.aswing.util.MCUtils.isMovieClipExist(_loc3_))
      {
         trace("level0 not exists");
         _loc3_ = _root;
      }
      return this.clip_mc.hitTest(_level0._xmouse,_level0._ymouse);
   }
   function getMousePosition()
   {
      return new org.aswing.geom.Point(this.root_mc._xmouse,this.root_mc._ymouse);
   }
   function globalToComponent(p)
   {
      var _loc2_ = new org.aswing.geom.Point(p.x,p.y);
      this.root_mc.globalToLocal(_loc2_);
      return _loc2_;
   }
   function componentToGlobal(p)
   {
      var _loc2_ = new org.aswing.geom.Point(p.x,p.y);
      this.root_mc.localToGlobal(_loc2_);
      return _loc2_;
   }
   function getFocusCycleRootAncestor()
   {
      var _loc2_ = this.getParent();
      while(_loc2_ != null && !_loc2_.isFocusCycleRoot())
      {
         _loc2_ = _loc2_.getParent();
      }
      return _loc2_;
   }
   function isFocusCycleRootOfContainer(container)
   {
      var _loc2_ = this.getFocusCycleRootAncestor();
      return _loc2_ == container;
   }
   function isShowing()
   {
      if(this.isDisplayable() && this.isVisible())
      {
         if(this.parent == null)
         {
            return true;
         }
         return this.parent.isShowing();
      }
      return false;
   }
   function isFocusOwner()
   {
      return org.aswing.FocusManager.getCurrentManager().getFocusOwner() == this;
   }
   function requestFocus()
   {
      var _loc2_;
      if(this.isShowing() && this.isFocusable())
      {
         _loc2_ = org.aswing.FocusManager.getCurrentManager().getFocusOwner();
         if(_loc2_ != this)
         {
            if(this.canChangeFocusFromComponent(_loc2_))
            {
               org.aswing.FocusManager.getCurrentManager().setFocusOwner(this);
               _loc2_.__onFocusLost();
               this.__onFocusGained();
               this.activeWindowOwner();
               return true;
            }
         }
      }
      return false;
   }
   function canChangeFocusFromComponent(currentFocusOwner)
   {
      var _loc2_ = org.aswing.FocusManager.getCurrentManager().getActiveWindow();
      var _loc3_ = org.aswing.ASWingUtils.getWindowAncestor(this);
      if(_loc3_ != _loc2_ && this != _loc3_ && (_loc2_ != null && _loc2_.isModal()))
      {
         return true;
      }
      return true;
   }
   function activeWindowOwner()
   {
      var _loc2_ = org.aswing.ASWingUtils.getWindowAncestor(this);
      if(_loc2_ != null)
      {
         _loc2_.setActive(true);
      }
   }
   function transferFocus()
   {
      return this.transferFocusWithDirection(1);
   }
   function transferFocusBackward()
   {
      return this.transferFocusWithDirection(-1);
   }
   function transferFocusWithDirection(dir)
   {
      var _loc2_ = this.getFocusCycleRootAncestor();
      var _loc3_ = this;
      while(_loc2_ != null && !(_loc2_.isShowing() && _loc2_.isFocusable() && _loc2_.isEnabled()))
      {
         _loc3_ = _loc2_;
         _loc2_ = _loc3_.getFocusCycleRootAncestor();
      }
      var _loc5_;
      var _loc4_;
      var _loc6_;
      if(_loc2_ != null)
      {
         _loc5_ = _loc2_.getFocusTraversalPolicy();
         if(dir < 0)
         {
            _loc4_ = _loc5_.getComponentBefore(_loc2_,_loc3_);
         }
         else
         {
            _loc4_ = _loc5_.getComponentAfter(_loc2_,_loc3_);
         }
         if(_loc4_ == null)
         {
            _loc4_ = _loc5_.getDefaultComponent(_loc2_);
         }
         if(_loc4_ != null)
         {
            _loc6_ = _loc4_.requestFocus();
            return _loc6_;
         }
      }
      return false;
   }
   function transferFocusUpCycle()
   {
      var _loc2_;
      _loc2_ = this.getFocusCycleRootAncestor();
      while(_loc2_ != null && !(_loc2_.isShowing() && _loc2_.isFocusable() && _loc2_.isEnabled()))
      {
         _loc2_ = _loc2_.getFocusCycleRootAncestor();
      }
      var _loc5_;
      var _loc3_;
      var _loc4_;
      if(_loc2_ != null)
      {
         _loc5_ = _loc2_.getFocusCycleRootAncestor();
         org.aswing.FocusManager.getCurrentManager().setCurrentFocusCycleRoot(_loc5_ == null ? _loc2_ : _loc5_);
         _loc2_.requestFocus();
      }
      else
      {
         _loc3_ = !(this instanceof org.aswing.Container) ? this.getParent() : org.aswing.Container(this);
         while(_loc3_ != null && !(_loc3_ instanceof org.aswing.JWindow))
         {
            _loc3_ = _loc3_.getParent();
         }
         if(_loc3_ != null)
         {
            _loc4_ = _loc3_.getFocusTraversalPolicy().getDefaultComponent(_loc3_);
            if(_loc4_ != null)
            {
               org.aswing.FocusManager.getCurrentManager().setCurrentFocusCycleRoot(_loc3_);
               _loc4_.requestFocus();
            }
         }
      }
   }
   function getFocusTraversalKeys(id)
   {
      var _loc2_ = this.focusTraversalKeys[id];
      var _loc3_;
      if(_loc2_ == null)
      {
         _loc3_ = this.getParent();
         if(_loc3_ != null)
         {
            _loc2_ = _loc3_.getFocusTraversalKeys(id);
         }
         else
         {
            _loc2_ = org.aswing.FocusManager.getCurrentManager().getDefaultFocusTraversalKeys(id);
         }
      }
      else
      {
         _loc2_ = _loc2_.concat();
      }
      return _loc2_;
   }
   function setFocusTraversalKeys(id, keys)
   {
      var _loc2_;
      if(this.focusTraversalKeys == null)
      {
         this.focusTraversalKeys = new Array();
         _loc2_ = 0;
         while(_loc2_ < org.aswing.FocusManager.TRAVERSAL_KEY_LENGTH)
         {
            this.focusTraversalKeys.push(null);
            _loc2_ = _loc2_ + 1;
         }
      }
      if(id >= 0 && id < org.aswing.FocusManager.TRAVERSAL_KEY_LENGTH)
      {
         this.focusTraversalKeys[id] = keys.concat();
      }
   }
   function isFocusable()
   {
      if(this.focusable === undefined)
      {
         return this.uiProperties.focusable == true;
      }
      return this.focusable;
   }
   function setFocusable(focusable)
   {
      this.focusable = focusable;
   }
   function addDragAcceptableInitiator(com)
   {
      if(this.dragAcceptableInitiator == null)
      {
         this.dragAcceptableInitiator = new org.aswing.util.HashMap();
      }
      this.dragAcceptableInitiator.put(com.getID(),true);
   }
   function removeDragAcceptableInitiator(com)
   {
      if(this.dragAcceptableInitiator != null)
      {
         this.dragAcceptableInitiator.remove(com.getID());
      }
   }
   function isDragAcceptableInitiator(com)
   {
      if(this.dragAcceptableInitiator != null)
      {
         return this.dragAcceptableInitiator.containsKey(com.getID());
      }
      return false;
   }
   function toString()
   {
      return "Component - " + this.name + " mc:" + this.root_mc;
   }
   function uninstallBorderWhenNextPaint(border)
   {
      org.aswing.overflow.ComponentDecorator.removeBorderWhenNextPaint(this,border);
   }
   function uninstallIconWhenNextPaint(icon)
   {
      org.aswing.overflow.ComponentDecorator.removeIconWhenNextPaint(this,icon);
   }
   function setConstraints(constraints)
   {
      this.constraints = constraints;
   }
   function getConstraints()
   {
      return this.constraints;
   }
   static function getOwnerComponent(mc)
   {
      var _loc2_;
      while(true)
      {
         _loc2_ = org.aswing.Component(mc[PATH_TO_OWNER_COMPONENT]);
         if(_loc2_ != null)
         {
            break;
         }
         mc = mc._parent;
         if(mc == null)
         {
            return null;
         }
      }
      return _loc2_;
   }
   function fireStateChanged()
   {
      this.dispatchEvent(this.createEventObj(ON_STATE_CHANGED));
   }
   function fireKeyDownEvent()
   {
      this.dispatchEvent(this.createEventObj(ON_KEY_DOWN));
   }
   function fireKeyUpEvent()
   {
      this.dispatchEvent(this.createEventObj(ON_KEY_UP));
   }
   function fireMouseWheelEvent(delta)
   {
      this.dispatchEvent(this.createEventObj(ON_MOUSE_WHEEL,delta));
   }
   function fireDragRecognizedEvent(touchedChild)
   {
      this.dispatchEvent(this.createEventObj(ON_DRAG_RECOGNIZED,touchedChild));
   }
   function fireDragEnterEvent(dragInitiator, sourceData, mousePos)
   {
      this.dispatchEvent(this.createEventObj(ON_DRAG_ENTER,dragInitiator,sourceData,mousePos));
   }
   function fireDragOverringEvent(dragInitiator, sourceData, mousePos)
   {
      this.dispatchEvent(this.createEventObj(ON_DRAG_OVERRING,dragInitiator,sourceData,mousePos));
   }
   function fireDragExitEvent(dragInitiator, sourceData, mousePos)
   {
      this.dispatchEvent(this.createEventObj(ON_DRAG_EXIT,dragInitiator,sourceData,mousePos));
   }
   function fireDragDropEvent(dragInitiator, sourceData, mousePos)
   {
      this.dispatchEvent(this.createEventObj(ON_DRAG_DROP,dragInitiator,sourceData,mousePos));
   }
   function supplyOnPress()
   {
      this.__onPress();
   }
   function click()
   {
      this.____onRollOver();
      this.____onPress();
      this.____onRelease();
      this.____onRollOut();
   }
   function __onPress()
   {
      pressingPoint = this.getMousePosition();
      pressingComponent = this;
      this.parent.__onChildPressed(this);
      this.dispatchEvent(this.createEventObj(ON_PRESS));
      this.requestFocus();
   }
   function __onRelease()
   {
      this.dispatchEvent(this.createEventObj(ON_RELEASE));
   }
   function __onReleaseOutside()
   {
      this.dispatchEvent(this.createEventObj(ON_RELEASEOUTSIDE));
   }
   function __onRollOver()
   {
      this.dispatchEvent(this.createEventObj(ON_ROLLOVER));
   }
   function __onRollOut()
   {
      this.dispatchEvent(this.createEventObj(ON_ROLLOUT));
   }
   function __onDragOver()
   {
      this.dispatchEvent(this.createEventObj(ON_DRAGOVER));
   }
   function __onDragOut()
   {
      this.dispatchEvent(this.createEventObj(ON_DRAGOUT));
   }
   function __onClick()
   {
      var _loc2_ = getTimer();
      var _loc3_ = this.getMousePosition();
      if(_loc3_.equals(this._lastClickPoint) && _loc2_ - this.lastClickTime < MAX_CLICK_INTERVAL)
      {
         this.clickCount++;
      }
      else
      {
         this.clickCount = 1;
      }
      this.lastClickTime = _loc2_;
      this.dispatchEvent(this.createEventObj(ON_CLICKED,this.clickCount));
      this._lastClickPoint = _loc3_;
   }
   function __onFocusGained()
   {
      if(this.isFocusOwner() && org.aswing.FocusManager.getCurrentManager().isTraversing())
      {
         this.ui.paintFocus(this,this.getFocusGraphics());
      }
      this.__onFocusGainedExtraFix();
      this.dispatchEvent(this.createEventObj(ON_FOCUS_GAINED));
   }
   function __onFocusLost()
   {
      this.clearFocusGraphicsByUI();
      this.dispatchEvent(this.createEventObj(ON_FOCUS_LOST));
   }
   function getInternalFocusObj()
   {
      return this.clip_mc;
   }
   function __onFocusGainedExtraFix()
   {
      org.aswing.FocusManager.getCurrentManager().receiveFocus(this.getInternalFocusObj());
   }
   function ____onPress()
   {
      this.__onPress();
   }
   function ____onRelease()
   {
      this.__onRelease();
      this.__onClick();
   }
   function ____onReleaseOutside()
   {
      this.__onReleaseOutside();
   }
   function ____onRollOver()
   {
      this.__onRollOver();
   }
   function ____onRollOut()
   {
      this.__onRollOut();
   }
   function ____onDragOver()
   {
      this.__onDragOver();
   }
   function ____onDragOut()
   {
      this.__onDragOut();
   }
}
