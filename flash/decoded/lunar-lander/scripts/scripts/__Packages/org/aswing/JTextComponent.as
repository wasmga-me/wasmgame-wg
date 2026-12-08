class org.aswing.JTextComponent extends org.aswing.Component
{
   var ____onRollOut;
   var ____onRollOver;
   var autoSizedSize;
   var autoSizedToCountPrefferedSize;
   var columnRowCounted;
   var columnWidth;
   var condenseWhite;
   var createEventObj;
   var createTextField;
   var css;
   var dispatchEvent;
   var editable;
   var font;
   var getFont;
   var getForeground;
   var getPaintBounds;
   var heightMargin;
   var html;
   var isDisplayable;
   var isEnabled;
   var isFocusOwner;
   var isTextRollOver;
   var keyRecordListener;
   var lastBeginIndex;
   var lastCaretIndex;
   var lastEndIndex;
   var listeners;
   var maxChars;
   var mouseMoveListenerForRolls;
   var moustUpListenerForRegainFocus;
   var password;
   var regainTextFocusEnabled;
   var repaint;
   var requestFocus;
   var restrict;
   var revalidate;
   var root_mc;
   var rowHeight;
   var setName;
   var text;
   var textField;
   var textFormat;
   var textListener;
   var trigger_mc;
   var ui;
   var widthMargin;
   static var mouseRecordListener;
   static var ON_TEXT_SCROLLED = "onTextScrolled";
   static var ON_TEXT_CHANGED = "onTextChanged";
   static var defaultRegainTextFocusEnabled = true;
   function JTextComponent()
   {
      super();
      this.setName("JTextComponent");
      this.textFormat = org.aswing.ASTextFormat.getASTextFormatWithASFont(this.font);
      this.text = "";
      this.columnRowCounted = false;
      this.autoSizedToCountPrefferedSize = false;
      this.html = false;
      this.password = false;
      this.maxChars = null;
      this.restrict = null;
      this.editable = true;
      this.condenseWhite = false;
      this.regainTextFocusEnabled = null;
      this.isTextRollOver = false;
      this.lastBeginIndex = 0;
      this.lastEndIndex = 0;
      this.lastCaretIndex = 0;
      this.keyRecordListener = new Object();
      this.keyRecordListener[org.aswing.Component.ON_KEY_DOWN] = org.aswing.util.Delegate.create(this,this.__recordSelectionWhenKeyDown);
      this.addEventListener(this.keyRecordListener);
      if(mouseRecordListener == undefined)
      {
         mouseRecordListener = new Object();
         mouseRecordListener.onMouseDown = org.aswing.util.Delegate.create(org.aswing.JTextComponent,__recordSelectionWhenMouseDown);
         Mouse.addListener(mouseRecordListener);
      }
      this.textListener = new Object();
      this.textListener.onChanged = org.aswing.util.Delegate.create(this,this.____uiTextChanged);
      this.textListener.onScroller = org.aswing.util.Delegate.create(this,this.____uiTextScrolled);
   }
   function __recordSelectionWhenKeyDown()
   {
      this.recordSelection();
   }
   static function __recordSelectionWhenMouseDown()
   {
      var _loc1_ = org.aswing.FocusManager.getCurrentManager().getFocusOwner();
      var _loc2_;
      if(_loc1_ instanceof org.aswing.JTextComponent)
      {
         _loc2_ = org.aswing.JTextComponent(_loc1_);
         _loc2_.recordSelection();
      }
   }
   function recordSelection()
   {
      this.lastBeginIndex = Selection.getBeginIndex();
      this.lastEndIndex = Selection.getEndIndex();
      this.lastCaretIndex = Selection.getCaretIndex();
   }
   function getUI()
   {
      return org.aswing.plaf.TextUI(this.ui);
   }
   function setUI(ui)
   {
      super.setUI(ui);
   }
   function updateUI()
   {
   }
   function addChangeListener(func, obj)
   {
      return this.addEventListener(ON_TEXT_CHANGED,func,obj);
   }
   function addEventListener(eventTypeOrLis, func, obj)
   {
      var _loc3_ = super.addEventListener(eventTypeOrLis,func,obj);
      this.checkRolls();
      return _loc3_;
   }
   function removeEventListener(listener)
   {
      super.removeEventListener(listener);
      this.checkRolls();
   }
   function setText(t)
   {
      if(t == null)
      {
         t = "";
      }
      if(t != this.text)
      {
         this.text = t;
         this.invalidateTextFieldAutoSizeToCountPrefferedSize();
         if(this.getTextField() != null)
         {
            if(this.isHtml())
            {
               this.getTextField().styleSheet = this.getCSS();
               this.getTextField().htmlText = this.text;
            }
            else
            {
               this.getTextField().text = this.text;
            }
         }
         else
         {
            this.repaint();
            this.dispatchEvent(ON_TEXT_CHANGED,this.createEventObj(ON_TEXT_CHANGED));
         }
         if(this.isAutoSize())
         {
            this.revalidate();
         }
      }
   }
   function getText()
   {
      return this.text;
   }
   function setCaretIndex(caretIndex)
   {
      this.lastCaretIndex = caretIndex;
      this.setSelection(caretIndex,caretIndex);
   }
   function setSelection(startIndex, endIndex)
   {
      this.lastBeginIndex = startIndex;
      this.lastEndIndex = endIndex;
      if(this.isTextFieldFocused())
      {
         Selection.setSelection(this.lastBeginIndex,this.lastEndIndex);
      }
   }
   function selectAll()
   {
      this.lastCaretIndex = this.getText().length;
      this.setSelection(0,this.getText().length);
      this.getTextField().hscroll = this.getTextField().maxhscroll;
   }
   function getCaretIndex()
   {
      return this.lastCaretIndex;
   }
   function getSelectionStart()
   {
      return this.lastBeginIndex;
   }
   function getSelectionEnd()
   {
      return this.lastEndIndex;
   }
   function appendText(t)
   {
      this.setText(this.text + t);
   }
   function insertText(t, position)
   {
      if(position <= 0)
      {
         this.setText(t + this.text);
      }
      else
      {
         this.setText(this.text.substr(0,position) + t + this.text.substr(position));
      }
   }
   function setHtml(enabled)
   {
      if(this.html != enabled)
      {
         this.html = enabled;
         this.invalidateTextFieldAutoSizeToCountPrefferedSize();
         if(this.getTextField() != null)
         {
            this.applyPropertiesToText(this.getTextField(),false);
            this.applyBoundsToText(this.getTextField(),this.getPaintBounds());
         }
         else
         {
            this.repaint();
         }
         this.revalidate();
      }
   }
   function isHtml()
   {
      return this.html;
   }
   function setPasswordField(p)
   {
      if(this.password != p)
      {
         this.password = p;
         if(this.getTextField() != null)
         {
            this.getTextField().password = p;
         }
         this.repaint();
      }
   }
   function isPasswordField()
   {
      return this.password;
   }
   function setMaxChars(count)
   {
      if(this.maxChars != count)
      {
         this.maxChars = count;
         if(this.getTextField() != null)
         {
            this.getTextField().maxChars = count;
         }
         this.repaint();
         this.revalidate();
      }
   }
   function getMaxChars()
   {
      return this.maxChars;
   }
   function setRestrict(r)
   {
      if(this.restrict !== r)
      {
         this.restrict = r;
         if(this.getTextField() != null)
         {
            this.getTextField().restrict = r;
         }
         this.repaint();
         this.revalidate();
      }
   }
   function getRestrict()
   {
      return this.restrict;
   }
   function setCondenseWhite(b)
   {
      if(this.condenseWhite != b)
      {
         this.condenseWhite = b;
         if(this.getTextField() != null)
         {
            this.getTextField().condenseWhite = b;
         }
         this.repaint();
         this.revalidate();
      }
   }
   function isCondenseWhite()
   {
      return this.condenseWhite;
   }
   function setEnabled(enabled)
   {
      var _loc3_ = this.isEnabled();
      super.setEnabled(enabled);
      if(_loc3_ != enabled)
      {
         if(this.getTextField() != null)
         {
            this.getTextField().selectable = enabled;
         }
         this.repaint();
      }
   }
   function setEditable(editable)
   {
      if(this.editable != editable)
      {
         this.editable = editable;
         if(this.getTextField() != null)
         {
            this.getTextField().type = !editable ? "dynamic" : "input";
         }
         this.repaint();
      }
   }
   function isEditable()
   {
      return this.editable;
   }
   function getTextLength()
   {
      return this.getText().length;
   }
   function isTextFieldFocused()
   {
      return eval(Selection.getFocus()) == this.textField;
   }
   function isRegainTextFocusEnabled()
   {
      return this.regainTextFocusEnabled == null ? isDefaultRegainTextFocusEnabled() : this.regainTextFocusEnabled;
   }
   function setRegainTextFocusEnabled(b)
   {
      this.regainTextFocusEnabled = b;
   }
   static function isDefaultRegainTextFocusEnabled()
   {
      return defaultRegainTextFocusEnabled;
   }
   static function setDefaultRegainTextFocusEnabled(b)
   {
      defaultRegainTextFocusEnabled = b;
   }
   function setTextFormat(tf)
   {
      var _loc2_ = tf.clone();
      this.setFont(_loc2_.getASFont());
      this.invalidateColumnRowSize();
      this.textFormat = _loc2_;
   }
   function setFont(f)
   {
      if(this.getFont() != f)
      {
         this.invalidateColumnRowSize();
         this.invalidateTextFieldAutoSizeToCountPrefferedSize();
         super.setFont(f);
         this.textFormat.setASFont(f);
      }
   }
   function getTextFormat()
   {
      return this.textFormat.clone();
   }
   function create()
   {
      super.create();
      this.textField = this.createTextField("textField");
      this.textField.addListener(this.textListener);
      this.textField.onSetFocus = org.aswing.util.Delegate.create(this,this.____uiTextSetFocus);
      this.textField.onKillFocus = org.aswing.util.Delegate.create(this,this.____uiTextKilledFocus);
      this.applyPropertiesToText(this.textField,false);
      this.applyBoundsToText(this.textField,this.getPaintBounds());
      var _loc3_ = this.textField;
      if(this.isHtml())
      {
         this.textField.styleSheet = this.getCSS();
         this.textField.htmlText = this.text;
      }
      else
      {
         this.textField.text = this.text;
      }
      this.textField.background = false;
   }
   function paint(b)
   {
      super.paint(b);
      var _loc3_ = this.textField;
      this.applyPropertiesToText(_loc3_,false);
      this.applyBoundsToText(_loc3_,b);
   }
   function applyPropertiesToText(t, autoSize)
   {
      this.applyPropertiesToTextExceptTextAndFormat(t,autoSize);
      if(this.isHtml())
      {
         if(t.htmlText != this.text)
         {
            t.styleSheet = this.getCSS();
            t.htmlText = this.text != null ? this.text : "";
         }
      }
      else
      {
         if(t.text != this.text)
         {
            t.text = this.text != null ? this.text : "";
         }
         org.aswing.ASWingUtils.applyTextFormatAndColor(t,this.textFormat,this.getForeground());
      }
   }
   function applyPropertiesToTextExceptTextAndFormat(t, autoSize)
   {
      t.autoSize = autoSize;
      t.wordWrap = this.isWordWrap();
      if(this.isWordWrap())
      {
         t._width = this.getWordWrapWidth();
      }
      t.background = false;
      t.border = false;
      t.type = !this.isEditable() ? "dynamic" : "input";
      t.selectable = this.isEnabled();
      t.maxChars = this.getMaxChars();
      t.html = this.isHtml();
      t.restrict = this.getRestrict();
      t.condenseWhite = this.isCondenseWhite();
      t.password = this.isPasswordField();
      t.multiline = this.isMultiline();
   }
   function applyBoundsToText(t, b)
   {
      t._x = b.x;
      t._y = b.y;
      t._width = b.width;
      t._height = b.height;
   }
   function getTextField()
   {
      if(this.isDisplayable())
      {
         return this.textField;
      }
      return null;
   }
   function isMultiline()
   {
      return false;
   }
   function isWordWrap()
   {
      return false;
   }
   function getWordWrapWidth()
   {
      return 0;
   }
   function getCSS()
   {
      return this.css;
   }
   function setCSS(css)
   {
      this.css = css;
      if(this.isHtml())
      {
         this.repaint();
         this.revalidate();
      }
   }
   function getInternalFocusObj()
   {
      return this.getTextField();
   }
   function retrieveTextFromTextField()
   {
      if(this.isHtml())
      {
         this.text = this.getTextField().htmlText;
      }
      else
      {
         this.text = this.getTextField().text;
      }
   }
   function __uiTextChanged()
   {
      this.retrieveTextFromTextField();
      var _loc2_;
      if(!this.isMultiline())
      {
         if(Key.getCode() == 17 || Key.getCode() == 13)
         {
            _loc2_ = 0;
            while(_loc2_ < this.text.length)
            {
               if(this.text.charCodeAt(_loc2_) == 13)
               {
                  this.text = this.text.substring(0,_loc2_) + this.text.substring(_loc2_ + 1);
                  if(this.isHtml())
                  {
                     this.getTextField().htmlText = this.text;
                  }
                  else
                  {
                     this.getTextField().text = this.text;
                  }
                  return undefined;
               }
               _loc2_ = _loc2_ + 1;
            }
         }
      }
      this.invalidateTextFieldAutoSizeToCountPrefferedSize();
      this.dispatchEvent(ON_TEXT_CHANGED,this.createEventObj(ON_TEXT_CHANGED));
   }
   function __uiTextScrolled()
   {
      this.dispatchEvent(ON_TEXT_SCROLLED,this.createEventObj(ON_TEXT_SCROLLED));
   }
   function __uiTextSetFocus(oldFocus)
   {
      if(!this.isFocusOwner())
      {
         this.requestFocus();
      }
   }
   function __uiTextKilledFocus(newFocus)
   {
      if(this.isRegainTextFocusEnabled() && this.isFocusOwner())
      {
         Mouse.removeListener(this.moustUpListenerForRegainFocus);
         this.moustUpListenerForRegainFocus = {onMouseUp:org.aswing.util.Delegate.create(this,this.__nextMouseUped)};
         Mouse.addListener(this.moustUpListenerForRegainFocus);
      }
   }
   function __nextMouseUped()
   {
      Mouse.removeListener(this.moustUpListenerForRegainFocus);
      if(this.isFocusOwner())
      {
         this.startWaitToResumeTheSelectionNextTime();
      }
   }
   function startWaitToResumeTheSelectionNextTime()
   {
      org.aswing.RepaintManager.getInstance().addCallAfterNextPaintTime(org.aswing.util.Delegate.create(this,this.__resumeTheSelectionAtNextTime));
   }
   function __resumeTheSelectionAtNextTime()
   {
      if(this.isFocusOwner())
      {
         this.resumeTheSelection();
      }
   }
   function resumeTheSelection()
   {
   }
   function ____uiTextChanged()
   {
      this.__uiTextChanged();
   }
   function ____uiTextScrolled()
   {
      this.__uiTextScrolled();
   }
   function ____uiTextSetFocus(oldFocus)
   {
      this.__uiTextSetFocus(oldFocus);
   }
   function ____uiTextKilledFocus(newFocus)
   {
      this.__uiTextKilledFocus(newFocus);
   }
   function countPreferredSize()
   {
      trace("Subclass of JTextComponent need implement this method : countPreferredSize!");
      throw new Error("Subclass of JTextComponent need implement this method : countPreferredSize!");
   }
   function getColumnWidth()
   {
      if(!this.columnRowCounted)
      {
         this.countColumnRowSize();
      }
      return this.columnWidth;
   }
   function getRowHeight()
   {
      if(!this.columnRowCounted)
      {
         this.countColumnRowSize();
      }
      return this.rowHeight;
   }
   function getWidthMargin()
   {
      if(!this.columnRowCounted)
      {
         this.countColumnRowSize();
      }
      return this.widthMargin;
   }
   function getHeightMargin()
   {
      if(!this.columnRowCounted)
      {
         this.countColumnRowSize();
      }
      return this.heightMargin;
   }
   function isAutoSize()
   {
      return true;
   }
   function countColumnRowSize()
   {
      var _loc2_ = this.textFormat.getTextExtent("mmmmm");
      this.columnWidth = _loc2_.getWidth() / 5;
      this.rowHeight = _loc2_.getHeight();
      this.widthMargin = _loc2_.getTextFieldWidth() - _loc2_.getWidth();
      this.heightMargin = _loc2_.getTextFieldHeight() - _loc2_.getHeight();
      this.columnRowCounted = true;
   }
   function getTextFieldAutoSizedSize()
   {
      if(!this.autoSizedToCountPrefferedSize)
      {
         this.countAutoSizedSize();
         this.autoSizedToCountPrefferedSize = true;
      }
      return this.autoSizedSize;
   }
   function countAutoSizedSize()
   {
      var _loc3_ = org.aswing.Component.creater.createTF(_root,"tempText");
      this.applyPropertiesToText(_loc3_,true);
      this.autoSizedSize = new org.aswing.geom.Dimension(_loc3_._width + 4,_loc3_._height + 10);
      _loc3_.removeTextField();
      delete _root[_loc3_._name];
   }
   function invalidateColumnRowSize()
   {
      this.columnRowCounted = false;
   }
   function invalidateTextFieldAutoSizeToCountPrefferedSize()
   {
      this.autoSizedToCountPrefferedSize = false;
   }
   function checkRolls()
   {
      var _loc2_ = 0;
      while(_loc2_ < this.listeners.length)
      {
         if(this.listeners[_loc2_][org.aswing.Component.ON_ROLLOVER] != undefined || this.listeners[_loc2_][org.aswing.Component.ON_ROLLOUT] != undefined)
         {
            this.setListenRolls(true);
            return undefined;
         }
         _loc2_ = _loc2_ + 1;
      }
      this.setListenRolls(false);
   }
   function setListenRolls(b)
   {
      if(b && this.mouseMoveListenerForRolls == null)
      {
         this.mouseMoveListenerForRolls = new Object();
         this.mouseMoveListenerForRolls.onMouseMove = org.aswing.util.Delegate.create(this,this.__mouseMoveForRolls);
         Mouse.addListener(this.mouseMoveListenerForRolls);
         this.trigger_mc.onRollOver = undefined;
         this.trigger_mc.onRollOut = undefined;
      }
      else if(this.mouseMoveListenerForRolls != null && !b)
      {
         Mouse.removeListener(this.mouseMoveListenerForRolls);
         this.trigger_mc.onRollOver = org.aswing.util.Delegate.create(this,this.____onRollOver);
         this.trigger_mc.onRollOut = org.aswing.util.Delegate.create(this,this.____onRollOut);
         this.mouseMoveListenerForRolls = null;
      }
   }
   function initActive()
   {
      super.initActive();
      if(this.mouseMoveListenerForRolls != null)
      {
         this.trigger_mc.onRollOver = undefined;
         this.trigger_mc.onRollOut = undefined;
      }
   }
   function __mouseMoveForRolls()
   {
      var _loc2_ = this.root_mc;
      if(_loc2_ == null)
      {
         return undefined;
      }
      var _loc4_ = _loc2_._parent._xmouse;
      var _loc3_ = _loc2_._parent._ymouse;
      if(_loc4_ >= _loc2_._x && _loc4_ <= _loc2_._x + _loc2_._width && _loc3_ >= _loc2_._y && _loc3_ <= _loc2_._y + _loc2_._height)
      {
         if(!this.isTextRollOver)
         {
            this.____onRollOver();
            this.isTextRollOver = true;
         }
      }
      else if(this.isTextRollOver)
      {
         this.____onRollOut();
         this.isTextRollOver = false;
      }
   }
}
